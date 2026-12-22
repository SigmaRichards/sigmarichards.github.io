use md5::{Md5, Digest};
use ebook_rs::Book;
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
    async fn from_file_bytes_fut<F: FnMut() -> T, T: Future, R: std::io::Read>(file: &mut R, bytes: usize, mut f: F) -> Option<Self> {
        const CHUNK_SIZE: usize = 65536;
        let mut buf  = vec![0u8; CHUNK_SIZE];
        let mut hasher = Md5::new();
        let mut bytes_read = 0;
        while bytes_read < bytes {
            let bytes_remain = bytes - bytes_read;
            let cchunk = if bytes_remain < CHUNK_SIZE {bytes_remain} else {CHUNK_SIZE};
            let cbuf : &mut [u8]= &mut buf[0..cchunk];
            if let Err(_e) = file.read_exact(cbuf) {
                return None;
            }
            hasher.update(cbuf);
            bytes_read += cchunk;
            f().await;
        }
        Some(Self {bytes: hasher.finalize().to_vec()})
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
    pub async fn decode_fut<F: FnMut() -> T, T: Future, R: std::io::Read>(file: &mut R, mut f: F) -> Result<Self, String> {
        let text_count = {
            let mut buf = [0u8; 4];
            file.read_exact(&mut buf)
                .map_err(|e| format!("Failed to get text byte count: {}", e))?;
            u32::from_le_bytes(buf)
        };
        f().await;
        let name_count = {
            let mut buf = [0u8; 2];
            file.read_exact(&mut buf)
                .map_err(|e| format!("Failed to get name byte count: {}", e))?;
            u16::from_le_bytes(buf)
        };
        f().await;
        let name = {
            let mut buf = vec![0u8; name_count.into()];
            file.read_exact(&mut buf)
                .map_err(|e| format!("Failed to get name bytes: {}", e))?;
            String::from_utf8(buf)
                .map_err(|e| format!("Failed to UTF8 decode name: {}", e))?
        };
        f().await;
        let text = {
            let mut buf = vec![0u8; text_count as usize];
            file.read_exact(&mut buf)
                .map_err(|e| format!("Failed to get text bytes: {}", e))?;
            String::from_utf8(buf)
                .map_err(|e| format!("Failed to UTF8 decode text: {}", e))?
        };
        f().await;
        // Confirm bytes at end match bytes at start
        let new_text_count = {
            let mut buf = [0u8; 4];
            file.read_exact(&mut buf)
                .map_err(|e| format!("Failed to get tail text count: {}", e))?;
            u32::from_le_bytes(buf)
        };
        if new_text_count != text_count {
            return Err("Tail text count differs".to_string());
        }
        f().await;
        let new_name_count = {
            let mut buf = [0u8; 2];
            file.read_exact(&mut buf)
                .map_err(|e| format!("Failed to get tail name count: {}", e))?;
            u16::from_le_bytes(buf)
        };
        if new_name_count != name_count {
            return Err("Tail name count differs".to_string());
        }
        Ok(Self::new(name, text))
    }
    pub fn decode<R: std::io::Read>(file: &mut R) -> Result<Self, String> {
        // This seems weird but I had some weirdness because of reentrant behaviour for the
        // executor
        let ret = {
            futures::executor::block_on(Self::decode_fut(file, || futures::future::always_ready(|| ())))
        };
        ret
    }
    pub fn encode(&self) -> Vec<u8> {
        // This seems weird but I had some weirdness because of reentrant behaviour for the
        // executor
        let ret = 
            {futures::executor::block_on(self.encode_fut(|| futures::future::always_ready(|| ())))
        };
        ret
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
    pub async fn decode_fut<F: Clone + FnMut() -> T, T: Future, R: std::io::Read + std::io::Seek>(file: &mut R, mut f: F) -> Result<Self, String> {
        let hash_string = {
            let mut buf = vec![0u8;32];
            file.read_exact(&mut buf)
                .map_err(|e| format!("Failed to read hash bytes: {}", e))?;
            String::from_utf8(buf)
                .map_err(|e| format!("Failed to decode UTF8 hash: {}", e))?
        };
        f().await;
        let pos_top = file.stream_position()
            .map_err(|e| format!("Failed to get position: {}", e))?;
        let chap_count = {
            let mut buf = [0u8; 4];
            file.read_exact(&mut buf)
                .map_err(|e| format!("Failed to read chapter count: {}", e))?;
            u32::from_le_bytes(buf)
        };
        f().await;
        let name_count = {
            let mut buf = [0u8; 2];
            file.read_exact(&mut buf)
                .map_err(|e| format!("Failed to read name count: {}", e))?;
            u16::from_le_bytes(buf)
        };
        f().await;
        let name = {
            let mut buf = vec![0u8; name_count.into()];
            file.read_exact(&mut buf)
                .map_err(|e| format!("Failed to read name bytes: {}", e))?;
            String::from_utf8(buf)
                .map_err(|e| format!("Failed to decode UTF8 name: {}", e))?
        };
        f().await;
        let mut sections : Vec<FukSection> = Vec::new();
        for _ in 0..chap_count {
            sections.push(
                FukSection::decode_fut(file, f.clone())
                    .await
                    .map_err(|e| format!("Failed to decode section: {}", e))?
            );
            f().await;
        }
        let pos_bot = file.stream_position()
            .map_err(|e| format!("Failed to get position: {}", e))?;
        let n_bytes = pos_bot - pos_top;
        file.seek(std::io::SeekFrom::Start(pos_top))
            .map_err(|e| format!("Failed to return start position: {}", e))?;
        let real_hash = Hash::from_file_bytes_fut(file, n_bytes as usize, f).await
            .ok_or("Failed to generate hash from stream".to_string())?;
        let hash_str = format!("{}", real_hash);
        if hash_string != hash_str {
            Err("Hash does not match".to_string())
        }else{
            Ok(Self{title: name, sections})
        }
    }
    pub async fn encode_fut<F: Clone + FnMut() -> T, T: Future>(&self, mut f: F) -> Vec<u8> {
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
            out.extend_from_slice(&section.encode_fut(f.clone()).await);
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
    pub fn decode<R: std::io::Read + std::io::Seek>(file: &mut R) -> Result<Self, String> {
        // This seems weird but I had some weirdness because of reentrant behaviour for the
        // executor
        let ret = {
            futures::executor::block_on(Self::decode_fut(file, || futures::future::always_ready(|| ())))
        };
        ret
    }
    pub fn encode(&self) -> Vec<u8> {
        // This seems weird but I had some weirdness because of reentrant behaviour for the
        // executor
        let ret = {
            futures::executor::block_on(self.encode_fut(|| futures::future::always_ready(|| ())))
        };
        ret
    }
}

pub fn convert_to_fuk<'a, Bytes: AsRef<[u8]>>(bytes: &Bytes) -> Result<FukBook, String> {
    let ret = {
        futures::executor::block_on(convert_to_fuk_async(bytes, || futures::future::always_ready(|| ())))
    };
    ret
}

pub async fn convert_to_fuk_async<'a, Bytes: AsRef<[u8]>, F: FnMut() -> T, T: Future>(bytes: &Bytes, mut f: F) -> Result<FukBook, String> {
    let book = Book::options()
        .title_fallback("Untitled")
        //.enable_lazy() // Cannot use lazy on non-epub formats
        .open_bytes(bytes.as_ref())
        .map_err(|e| format!("failed to parse as eBook: {}", e))?;
    f().await;
    // Read TOC to get section titles
    let toc = {
        let mut toc  = HashMap::new();
        for navpoint in book.flatten_toc() {
            toc.insert(navpoint.full_path, navpoint.label);
            f().await;
        }
        toc
    };
    // Output object
    let mut fuk = FukBook {title: book.metadata().title.clone(), sections: Vec::new() };
    f().await;
    // Parse each item in the spine
    for (i, spine_item) in book.spine().iter().enumerate() {
        let section = book.section(spine_item.index)
            .map_err(|e| format!("failed to get section {}: {}", i, e))?;
        f().await;
        let html = section.raw_html;
        let text = clean_text(from_read(&html.as_bytes()[..], html.len())
            .map_err(|e| format!("failed to convert HTML in section {} to text: {}", i, e))?);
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
    Ok(fuk)
}
