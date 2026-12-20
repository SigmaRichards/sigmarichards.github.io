use std::collections::HashMap;

use gloo_console::log as println;
use web_sys::DragEvent;
use yew::{Component, Context, Html, html, Callback};
use yew::platform::spawn_local;
use yew::TargetCast;

use fuk_ebook::{future_fuk_from_ebook_bytes,FukBook};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url, HtmlInputElement, Event};

fn new_null_timer() -> gloo_timers::future::TimeoutFuture {
    gloo_timers::future::TimeoutFuture::new(0)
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

use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

async fn combine_to_zip(files: Vec<(String, FukBook)>) -> zip::result::ZipResult<Vec<u8>> {
    let cursor = Cursor::new(Vec::new());
    let mut writer = ZipWriter::new(cursor);
    let options = SimpleFileOptions::default();
    for (k, book) in files {
        let data = book.encode_fut(new_null_timer).await;
        let name = format!("{}.fuk",k);
        writer.start_file(name, options)?;
        writer.write_all(&data)?;
        new_null_timer().await;
    }
    let cursor = writer.finish()?;
    Ok(cursor.into_inner())
}

pub struct Details<T> {
    name: String,
    data: T,
}

pub enum FileStatus {
    Reading,
    FailedRead,
    Loaded(usize),
    FailedConvert,
    Converted(FukBook),
}
impl FileStatus {
    fn get_class(&self) -> &'static str {
        match self {
            FileStatus::Reading       => "bookItem reading",
            FileStatus::FailedRead    => "bookItem failedRead",
            FileStatus::Loaded(_)     => "bookItem loaded",
            FileStatus::FailedConvert => "bookItem failedConvert",
            FileStatus::Converted(_)  => "bookItem converted",
        }
    }
    fn is_ready(&self) -> bool {
        match self {
            FileStatus::Converted(_) => true,
            _ => false
        }

    }
    fn is_fail(&self) -> bool {
        match self {
            FileStatus::FailedRead    => true,
            FileStatus::FailedConvert => true,
            _ => false
        }

    }
}

impl std::fmt::Display for FileStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        match self {
            FileStatus::Reading       => write!(f, "opening"),
            FileStatus::FailedRead    => write!(f, "failed to open"),
            FileStatus::Loaded(count) => write!(f, "opened ({} bytes)", count),
            FileStatus::FailedConvert => write!(f, "failed to convert to FUK"),
            FileStatus::Converted(_)  => write!(f, "converted"),
        }
    }
}
fn show_file(file: &FileStatus, name: String) -> Html {
    match file {
        FileStatus::Converted(book) => {
            let bytes = book.encode();
            let fname = format!("{}.fuk", name);
            let onclick = Callback::from(move |_|{
                let _ = download_bytes(&bytes, &fname, "application/octet-stream");
            });
            html!{<div class={file.get_class()}><p>{format!("{}: {}", name, file)}</p><button onclick={onclick} class={"download"}>{"Download single"}</button></div>}
        },
        _ => {
            html!{<div class={file.get_class()}><p>{format!("{}: {}", name, file)}</p></div>}
        }
    }
}

pub enum Msg {
    Converted(Details<Option<FukBook>>),
    Loaded(Details<Option<usize>>),
    Opened(Option<web_sys::FileList>),
    ZipAll,
    ZipAvailable(Option<Vec<u8>>),
    ClearAll,
}

pub enum ZipStatus {
    Unrequested,
    Awaiting,
}
impl ZipStatus {
    fn enable_action(&self) -> bool {
        match self {
            ZipStatus::Unrequested => true,
            _ => false,
        }
    }
}

pub struct App {
    files:  HashMap<String, FileStatus>,
    zip:    ZipStatus,
}

impl Component for App {
    type Message = Msg;
    type Properties = ();
    fn create(_ctx: &Context<Self>) -> Self {
        App {files: HashMap::new(), zip: ZipStatus::Unrequested}//, spawner: OneshotSpawner::new()}
    }
    fn view(&self, ctx: &Context<Self>) -> Html {
        let noop_drag = Callback::from(|e: DragEvent| {
                e.prevent_default();
        });
        let file_count: usize = self.files.len();
        let fail_count: usize = self.files.iter().map(|(_,v)| v.is_fail() as usize).sum();
        let okay_count: usize = self.files.iter().map(|(_,v)| v.is_ready() as usize).sum();
        html!{
            <div id="app">
                <h2>{"FUK Converter"}</h2>
                <p id="description">{
                    "Drop your eBook files here and they'll be converted to FUK format."
                }</p>
                <div id="dropContainer">
                    <label for="file-upload">
                        <div id="innerContainer"
                            ondrop={ctx.link().callback(|event: DragEvent| {
                                event.prevent_default();
                                Msg::Opened(event.data_transfer().unwrap().files())
                            })}
                            ondragover={&noop_drag}
                            ondragenter={&noop_drag}
                            >
                            <i class="fa fa-cloud-upload"></i>
                            <p>{"Click here or drop your ebooks in this box"}</p>
                        </div>
                    </label>
                    <input id="file-upload" type="file" multiple={true} onchange={
                        ctx.link().callback(move |e: Event| {
                            let input: HtmlInputElement = e.target_unchecked_into();
                            Msg::Opened(input.files())
                        })
                    }/>
                </div>
                <div id="countSummary">
                    <p id="countReady">{format!("Ready: {}/{}", okay_count, file_count)}</p>
                    <p id="countFail" >{format!("Errors: {}/{}", fail_count, file_count)}</p>
                </div>
                <br/>
                <br/>
                <div id="allActions">
                    <div id="downloadAll">
                        <button
                            onclick={ctx.link().callback(|_| Msg::ZipAll)}
                            disabled={!(self.zip.enable_action() && (self.files.len() > 0))}
                        >
                            {"Download All"}
                        </button>
                    </div>
                    <div id="clearAll">
                        <button
                            onclick={ctx.link().callback(|_| Msg::ClearAll)}
                            disabled={!(self.zip.enable_action() && (self.files.len() > 0))}
                        >
                            {"Clear"}
                        </button>
                    </div>
                </div>
                <div id="fileContainer">
                    <h3>{"Files:"}</h3>
                    <ul>
                    for (k, v) in &self.files {
                        <li>{show_file(v, k.to_string())}</li>
                    }
                    </ul>
                </div>
                //<div id="downloadAll" disabled={!(self.zip.enable_action() && (self.files.len() > 0))}>
            </div>
        }
    }
    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::Opened(files) => {
                println!("Opened!");
                for file in gloo::file::FileList::from(files.expect("files")).iter() {
                    let link = ctx.link().clone();
                    let name = file.name().clone();
                    let value = file.clone();
                    spawn_local(async move {
                        let value = value;
                        let bytes = match gloo::file::futures::read_as_bytes(&value).await {
                            Ok(bytes) => {
                                let status = Some(bytes.len());
                                link.send_message(Msg::Loaded(Details {name: name.clone(), data:  status}));
                                bytes
                            },
                            Err(_) => {
                                let status = None;
                                link.send_message(Msg::Loaded(Details {name, data:  status}));
                                return;
                            }
                        };
                        let f = || gloo_timers::future::TimeoutFuture::new(0);
                        let book = future_fuk_from_ebook_bytes(&bytes, f).await;
                        link.send_message(Msg::Converted(Details{name, data: book}));
                    });
                    self.files.insert(file.name(), FileStatus::Reading);
                }
                true
            },
            Msg::Loaded(details) => {
                if !self.files.contains_key(&details.name) {
                    return false;
                }
                match &details.data {
                    Some(count) => {
                        self.files.insert(details.name, FileStatus::Loaded(*count));
                    },
                    None => {
                        self.files.insert(details.name, FileStatus::FailedRead);
                    }
                }
                true
            }
            Msg::Converted(details) => {
                if !self.files.contains_key(&details.name) {
                    return false;
                }
                match details.data {
                    Some(data) => {
                        self.files.insert(details.name, FileStatus::Converted(data));
                    },
                    None => {
                        self.files.insert(details.name, FileStatus::FailedConvert);
                    }
                }
                true
            }
            Msg::ZipAll => {
                let mut books = Vec::new();
                for (k, v) in self.files.iter_mut() {
                    if let FileStatus::Converted(book) = v {
                        books.push((k.clone(), book.clone()));
                    }
                }
                let link = ctx.link().clone();
                spawn_local(async move {
                    let zip = combine_to_zip(books).await;
                    link.send_message(Msg::ZipAvailable(zip.ok()));
                });
                false
            }
            Msg::ZipAvailable(mbytes) => {
                match mbytes {
                    Some(bytes) => {
                        let _ = download_bytes(&bytes, "allbooks.zip", "application/zip");
                    },
                    _ => {}
                }
                false
            }
            Msg::ClearAll => {
                self.files.clear();
                true
            }
        }
    }
}

fn main() {
    match gloo::utils::document().get_element_by_id("appRoot") {
        Some(root) => {
            yew::Renderer::<App>::with_root(root).render();
        },
        _ => {
            println!("Failed to find appRoot");
            yew::Renderer::<App>::new().render();
        }
    }

}

