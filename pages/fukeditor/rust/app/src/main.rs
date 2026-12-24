#![feature(mpsc_is_disconnected)]
mod loading;
use loading::loading_img;

use fuk_ebook::{FukBook, FukSection};

use std::sync::mpsc::{Sender, Receiver, TryRecvError, channel};

use pin_project::pin_project;
use web_sys::wasm_bindgen::JsCast;
use gloo_console::log as println;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsValue;
use web_sys::{HtmlInputElement, HtmlAnchorElement, Blob, Url , BlobPropertyBag};
use yew::{Html, html, Context, Callback, DragEvent, Event, TargetCast, InputEvent};
use yew::platform::spawn_local;


struct CancelHandle {
    sender: Sender<()>,
}
impl CancelHandle {
    fn new() -> (Self, Receiver<()>) {
        let (sender, receiver) = channel();
        (Self {sender}, receiver)
    }
    fn is_disconnected(&self) -> bool {
        self.sender.is_disconnected()
    }
}

#[pin_project]
struct CancelJob<T> {
    #[pin]
    future: T,
    receiver: Receiver<()>,
}
impl<T: Future> CancelJob<T> {
    fn new(future: T, receiver: Receiver<()>) -> Self {
        Self{
            future,
            receiver
        }
    }
}

impl<T: Future> Future for CancelJob<T> {
    type Output = Option<T::Output>;
    fn poll(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<Self::Output> {
        match self.receiver.try_recv() {
            Err(TryRecvError::Disconnected) => {
                return std::task::Poll::Ready(None);
            },
            _ => {/* do nothing */},
        }
        T::poll(self.project().future, cx).map(|v| Some(v))
    }
}

pub enum ModifySection {
    UpdateTitle(String),
    UpdateText(String),
}

pub enum ModifyBook {
    UpdateTitle(String),
    UpdateSection(usize, ModifySection),
    NewSection(usize),
    DeleteSection(usize),
}

pub enum ViewerMsg {
    LoadFailed,
    NewIndex(usize),
    NewFile(Option<web_sys::FileList>),
    NewBook(FukBook),
    ModifyCurrent(ModifyBook),
    Download,
    CloseCurrent,
}

fn download_bytes(bytes: &[u8], filename: &str, mime_type: &str) -> Result<(), JsValue> {
    let parts = js_sys::Array::new();
    parts.push(&js_sys::Uint8Array::from(bytes));

    let options = BlobPropertyBag::new();
    options.set_type(mime_type);

    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &options)?;
    let url = Url::create_object_url_with_blob(&blob)?;

    let window = web_sys::window().ok_or_else(|| JsValue::from_str("No window"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("No document"))?;

    let anchor = document
        .create_element("a")?
        .dyn_into::<HtmlAnchorElement>()?;

    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.click();

    // Revoke after the browser has had a chance to start the download.
    let url_to_revoke = url.clone();
    let callback = Closure::once_into_js(move || {
        let _ = Url::revoke_object_url(&url_to_revoke);
    });

    window.set_timeout_with_callback_and_timeout_and_arguments_0(
        callback.unchecked_ref(),
        1_000,
    )?;

    Ok(())
}

fn get_input_value(e: InputEvent) -> Option<String> {
    let target = e.target()?;
    let value = target.unchecked_into::<HtmlInputElement>().value();
    Some(value)
}

pub struct FukViewer {
    loading: Vec<CancelHandle>,
    books:   Vec<FukBook>,
    index:   usize,
}
impl FukViewer {
    fn clear_not_loading(&mut self) {
        self.loading.retain(|v| !v.is_disconnected());
    }
    fn is_loading(&self) -> bool {
        for a in &self.loading {
            if ! a.is_disconnected(){
                return true;
            }
        }
        false
    }
    fn file_dropper(&self, ctx: &Context<Self>) -> Html {
        let onchange  = ctx.link().callback(|e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            ViewerMsg::NewFile(input.files())
        });
        let ondrop    = ctx.link().callback(|e: DragEvent| {
            e.prevent_default();
            ViewerMsg::NewFile(e.data_transfer().unwrap().files())
        });
        let noop_drag = Callback::from(|e: DragEvent| {e.prevent_default();});
        html! {
            <div id="fileDropper">
                <label for="fileUpload">
                    <div
                        id="innerDropContainer"
                        ondrop={ondrop}
                        ondragover={&noop_drag}
                        ondragenter={&noop_drag}
                        >
                        <p><center>{"Click or drag files here to upload"}</center></p>
                    </div>
                </label>
                <input
                    id="fileUpload" 
                    type="file"
                    multiple={true}
                    onchange={onchange}
                />
            </div>
        }
    }
    fn view_book(&self, ctx: &Context<Self>) -> Html {
        if self.index >= self.books.len() {
            return html!{
                <p>{"Invalid index!"}</p>
            };
        }
        let book = &self.books[self.index];
        if book.sections.len() == 0 {
            ctx.link().send_message(ViewerMsg::ModifyCurrent(ModifyBook::NewSection(0)));
        }
        html!{
            <div class="bookContents">
                <br/>
                <div class="bookActions">
                    <button
                        id="downloadFuk"
                        onclick={ctx.link().callback(move |_| {
                            ViewerMsg::Download
                        })}
                    >{"Download Current"}
                    </button>
                    <button
                        id="closeFuk"
                        onclick={ctx.link().callback(move |_| {
                            ViewerMsg::CloseCurrent
                        })}
                    >{"Close Current"}
                    </button>
                </div>
                <br/>
                <hr/>
                <br/>
                <div id="bookTitle">
                    <label for="titleEdit">{"Book Title: "}</label>
                    <input 
                        id="titleEdit"
                        type="text"
                        value={book.title.clone()}
                        oninput={ctx.link().callback(move |e: InputEvent| {
                            ViewerMsg::ModifyCurrent(ModifyBook::UpdateTitle(get_input_value(e).expect("Input value should have target")))
                        })}
                    />
                </div>
                <p>{format!("Total Chapters: {}", book.sections.len())}</p>
                <br/>
                <div class="allBookChapters">
                for (i, chapter) in book.sections.iter().enumerate() {
                    <div class="bookChapter">
                        <div class="sectionTitle">
                            <h4>
                                <p>{format!("{}.", i+1)}</p>
                                <button onclick={ctx.link().callback(move |_| {
                                    ViewerMsg::ModifyCurrent(ModifyBook::NewSection(i))
                                })}>{"Insert Before"}</button>
                                <button onclick={ctx.link().callback(move |_| {
                                    ViewerMsg::ModifyCurrent(ModifyBook::NewSection(i+1))
                                })}>{"Insert After"}</button>
                                <button onclick={ctx.link().callback(move |_| {
                                    ViewerMsg::ModifyCurrent(ModifyBook::DeleteSection(i))
                                })}>{"Delete"}</button>
                            </h4>
                            <div class="sectionTitleEdit">
                                <label for={format!("titleEdit{}",i)}>{"Chapter Title: "}</label>
                                <input
                                    id={format!("titleEdit{}",i)}
                                    type="text"
                                    value={chapter.title.clone()}
                                    oninput={ctx.link().callback(move |e: InputEvent| {
                                        ViewerMsg::ModifyCurrent(
                                            ModifyBook::UpdateSection(i, 
                                                ModifySection::UpdateTitle(
                                                    get_input_value(e).expect("Input value should have target"))))
                                })}
                                />
                            </div>
                        </div>
                        <div class="chapterText">
                            <h4>{"Chapter Text"}</h4>
                            <textarea
                                value={chapter.text.clone()}
                                oninput={ctx.link().callback(move |e: InputEvent| {
                                    ViewerMsg::ModifyCurrent(
                                        ModifyBook::UpdateSection(i, 
                                            ModifySection::UpdateText(
                                                get_input_value(e).expect("Input value should have target"))))
                                })}
                            />
                            //for line in chapter.text.lines() {
                            //    <p>{line}</p>
                            //}
                        </div>
                    </div>
                }
                </div>
            </div>
        }
    }
    fn view_book_tab(&self, index: usize, book: &FukBook, ctx: &Context<Self>) -> Html {
        let onclick = ctx.link().callback(move |_| ViewerMsg::NewIndex(index));
        let cclass = if index != self.index {
            "tablinks"
        }else {
            "tablinks active"
        };
        html!{
            <button class={cclass} onclick={onclick}>{format!("{}: {}", index+1, &book.title)}</button>
        }
    }

    fn view_none(&self, _ctx: &Context<Self>) -> Html {
        html!{
            <div id="noBooks">
                <p>{"Load some book above to view it here!"}</p>
            </div>
        }
    }
}

impl yew::Component for FukViewer {
    type Message = ViewerMsg;
    type Properties = ();
    fn create(_ctx: &Context<Self>) -> Self {
        Self {books: Vec::new(), index: 0, loading: Vec::new()}
    }
    fn view(&self, ctx: &Context<Self>) -> Html {
        let loading_style = if self.is_loading() {""} else {"display:none;"};
        html!{
            <div id="viewerApp"> 
                <h2>{"FukEditor"}</h2> 
                {self.file_dropper(ctx)}
                <br/>
                <div id="loading" style={loading_style}>{loading_img()}</div>
                <br/>
                <button
                    id="createNew"
                    onclick={ctx.link().callback(move |_| {
                        ViewerMsg::NewBook(FukBook{title: "".to_string(), sections: vec![FukSection::new("".to_string(), "".to_string())]})
                    })}
                >{"Create New..."}</button>
                <br/>
                <br/>
                <hr/>
                <br/>
                {
                if self.books.len()  == 0 {
                    self.view_none(ctx)
                }else {
                    html!{
                        <div id="allBooks">
                            <div class="tab">
                            for (i, book) in self.books.iter().enumerate() {
                                {self.view_book_tab(i, &book, ctx)}
                            }
                            </div>
                            <div id="currentBook">{self.view_book(ctx)}</div>
                        </div>
                    }
                }
            }</div>
        }
    }
    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            ViewerMsg::LoadFailed => {
                self.clear_not_loading();
                true
            }
            ViewerMsg::CloseCurrent => {
                self.books.remove(self.index);
                self.index = 0;
                true
            }
            ViewerMsg::Download => {
                let data = self.books[self.index].encode();
                let _ = download_bytes(&data, "book.fuk", "application/octet-stream");
                false
            }
            ViewerMsg::NewFile(files) => {
                let files = match files {
                    Some(files) => files,
                    None => {
                        return false;
                    }
                };
                for file in gloo::file::FileList::from(files).iter() {
                    let (handle, receiver) = CancelHandle::new();
                    self.loading.push(handle);
                    let link = ctx.link().clone();
                    let file = file.clone();
                    spawn_local(async move {
                        let inner = async move {
                            let mut bytes = match gloo::file::futures::read_as_bytes(&file).await {
                                Ok(bytes) => std::io::Cursor::new(bytes),
                                Err(e) => {
                                    println!("Failed to load file: {}", e.to_string());
                                    return;
                                }
                            };
                            let book = FukBook::decode_fut(&mut bytes, || gloo_timers::future::TimeoutFuture::new(0)).await;
                            match book {
                                Ok(book) => {
                                    link.send_message(ViewerMsg::NewBook(book));
                                },
                                Err(e) => {
                                    println!("Invalid FUK book: {}", e);
                                    return;
                                }
                            }
                        };
                        let job = CancelJob::new(inner, receiver);
                        match job.await {
                            Some(()) => {
                                println!("Loaded successfully");
                            }
                            None => {
                                println!("Load cancelled early");
                            }
                        }
                    });
                }
                true
            },
            ViewerMsg::NewBook(book) => {
                self.clear_not_loading();
                println!("Got new book!");
                self.books.push(book);
                true
            },
            ViewerMsg::NewIndex(index) => {
                if self.index != index {
                    self.index = index;
                    true
                }else{
                    false
                }
            },
            ViewerMsg::ModifyCurrent(modify) => {
                let book: &mut FukBook = &mut self.books[self.index];
                match modify {
                    ModifyBook::UpdateTitle(title) => {
                        println!("Book new title");
                        book.title = title;
                    },
                    ModifyBook::UpdateSection(index, smodify) => {
                        let section : &mut FukSection = &mut book.sections[index];
                        match smodify {
                            ModifySection::UpdateTitle(title) => {
                                println!("Section new title");
                                section.title = title;
                            },
                            ModifySection::UpdateText(text) => {
                                println!("Section new text");
                                section.text = text;
                            },
                        }
                    },
                    ModifyBook::NewSection(index) => {
                        book.sections.insert(index, FukSection::new("".to_string(), "".to_string()));
                    },
                    ModifyBook::DeleteSection(index) => {
                        book.sections.remove(index);
                    }
                }
                true
            }
        }
    }
}

fn main() {
    match gloo::utils::document().get_element_by_id("appRoot") {
        Some(root) => {
            yew::Renderer::<FukViewer>::with_root(root).render();
        },
        _ => {
            yew::Renderer::<FukViewer>::new().render();
        }
    }
}
