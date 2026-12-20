use md5::{Md5, Digest};
use ebook_rs::{EpubArchive, Book};
use html2text::from_read;

use std::collections::HashMap;

struct Hash {
    bytes: Vec<u8>,
}
impl Hash {
    fn new<A: AsRef<[u8]>>(data: &A) -> Self {
        let mut hasher = Md5::new();
        hasher.update(data.as_ref());
        Self {bytes: hasher.finalize().to_vec()}
    }
}
impl std::fmt::Display for Hash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        for digit in &self.bytes {
            write!(f, "{:02x}", digit)?;
        }
        Ok(())
    }
}

pub fn clean_text(raw_text: String) -> String {
    let mut text = String::new();
    // Make all newlines \n
    for line in raw_text.lines() {
        text += "\n";
        text += line;
    }
    // Replace all double newlines with a single
    loop {
        let new = text.replace("\n\n", "\n");
        if new != text {
            text = new;
        }else {
            break;
        }
    }
    // Trim whitespace
    {
        let mut new = String::new();
        for line in text.lines() {
            for word in line.split_whitespace() {
                new += " ";
                new += word;
            }
            new += "\n";
        }
        new.trim().to_string()
    }
}

#[derive(serde::Serialize,serde::Deserialize,Clone)]
pub struct FukSection {
    pub title: String,
    pub text:  String, 
}
impl FukSection {
    pub fn new(title: String, text: String) -> Self {
        FukSection {title, text}
    }
    pub fn encode(&self) -> Vec<u8> {
        let text_bytes = self.text.as_bytes();
        let text_count = (text_bytes.len() as u32).to_le_bytes();
        let name_bytes = self.title.as_bytes();
        let name_count = (name_bytes.len() as u16).to_le_bytes();
        // Create output vec
        let mut out = Vec::new();
        out.extend_from_slice(&text_count);
        out.extend_from_slice(&name_count);
        out.extend_from_slice(&name_bytes);
        out.extend_from_slice(&text_bytes);
        out.extend_from_slice(&text_count);
        out.extend_from_slice(&name_count);
        out
    }
    pub async fn encode_fut<F: FnMut() -> T, T: Future>(&self, mut f: F) -> Vec<u8> {
        let text_bytes = self.text.as_bytes();
        let text_count = (text_bytes.len() as u32).to_le_bytes();
        f().await;
        let name_bytes = self.title.as_bytes();
        let name_count = (name_bytes.len() as u16).to_le_bytes();
        f().await;
        // Create output vec
        let mut out = Vec::new();
        out.extend_from_slice(&text_count);
        f().await;
        out.extend_from_slice(&name_count);
        f().await;
        out.extend_from_slice(&name_bytes);
        f().await;
        out.extend_from_slice(&text_bytes);
        f().await;
        out.extend_from_slice(&text_count);
        f().await;
        out.extend_from_slice(&name_count);
        f().await;
        out
    }
}

#[derive(serde::Serialize,serde::Deserialize,Clone)]
pub struct FukBook {
    pub title:    String,
    pub sections: Vec<FukSection>,
}
impl FukBook {
    pub fn encode(&self) -> Vec<u8> {
        let chap_count = (self.sections.len() as u32).to_le_bytes();
        let name_bytes = self.title.as_bytes();
        let name_count = (name_bytes.len() as u16).to_le_bytes();
        // 
        let mut out = Vec::new();
        out.extend_from_slice(&chap_count);
        out.extend_from_slice(&name_count);
        out.extend_from_slice(&name_bytes);
        for section in &self.sections {
            out.extend_from_slice(&section.encode());
        }
        // Get hash
        let hash = format!("{}", Hash::new(&out));
        if hash.len() != 32 {
            panic!("Hash MD5 not 32 bytes?");
        }
        let mut full = Vec::new();
        full.extend_from_slice(hash.as_bytes());
        full.extend_from_slice(&out);
        full
    }
    pub async fn encode_fut<F: FnMut() -> T, T: Future>(&self, mut f: F) -> Vec<u8> {
        let chap_count = (self.sections.len() as u32).to_le_bytes();
        let name_bytes = self.title.as_bytes();
        let name_count = (name_bytes.len() as u16).to_le_bytes();
        f().await;
        // 
        let mut out = Vec::new();
        out.extend_from_slice(&chap_count);
        out.extend_from_slice(&name_count);
        out.extend_from_slice(&name_bytes);
        f().await;
        for section in &self.sections {
            out.extend_from_slice(&section.encode());
            f().await;
        }
        // Get hash
        let hash = format!("{}", Hash::new(&out));
        if hash.len() != 32 {
            panic!("Hash MD5 not 32 bytes?");
        }
        f().await;
        let mut full = Vec::new();
        full.extend_from_slice(hash.as_bytes());
        f().await;
        full.extend_from_slice(&out);
        f().await;
        full
    }
}

pub fn fuk_from_ebook_bytes(bytes: &[u8]) -> Option<FukBook>{
    // Load ebook
    let book = Book::from_bytes(bytes).ok()?;
    // Read TOC to get section titles
    let toc = {
        let mut toc  = HashMap::new();
        for navpoint in book.flatten_toc() {
            toc.insert(navpoint.href, navpoint.label);
        }
        toc
    };
    // Output object
    let mut fuk = FukBook {title: book.metadata().title.clone(), sections: Vec::new() };
    // Parse each spine item
    for (i, spine_item) in book.spine().iter().enumerate() {
        let section = book.get_section(spine_item.index).ok()?;
        let html = section.raw_html;
        let text = clean_text(from_read(&html.as_bytes()[..], html.len()).ok()?);
        if text.len() == 0 {
            continue;
        }
        // Get title
        let title = match toc.get(&spine_item.href) {
            Some(label) => label.clone(),
            _ => format!("Section {} (Unnamed)", i + 1),
        };
        // Create section
        fuk.sections.push(FukSection::new(title, text));
    }
    // Return
    Some(fuk)
}

pub async fn future_fuk_from_ebook_bytes<F: FnMut() -> T, T: Future>(bytes: &[u8], mut f: F) -> Option<FukBook>{
    let archive = EpubArchive::from_bytes(bytes).ok()?;
    f().await;
    // Load ebook
    let book = Book::from_archive_lazy(archive, "No known title").ok()?;
    f().await;
    // Read TOC to get section titles
    let toc = {
        let mut toc  = HashMap::new();
        for navpoint in book.flatten_toc() {
            toc.insert(navpoint.href, navpoint.label);
        }
        toc
    };
    f().await;
    // Output object
    let mut fuk = FukBook {title: book.metadata().title.clone(), sections: Vec::new() };
    f().await;
    // Parse each spine item
    for (i, spine_item) in book.spine().iter().enumerate() {
        let section = book.get_section(spine_item.index).ok()?;
        f().await;
        let html = section.raw_html;
        let text = clean_text(from_read(&html.as_bytes()[..], html.len()).ok()?);
        f().await;
        if text.len() == 0 {
            continue;
        }
        // Get title
        let title = match toc.get(&spine_item.href) {
            Some(label) => label.clone(),
            _ => format!("Section {} (Unnamed)", i + 1),
        };
        // Create section
        fuk.sections.push(FukSection::new(title, text));
        f().await;
    }
    // Return
    Some(fuk)
}
