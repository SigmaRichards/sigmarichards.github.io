use ebook_rs::{EpubArchive, Book};

fn main() {
    let src = "/home/danielh/Shared/GeneralShared/Projects/BookEncode/test_books/The Lion, The Witch and the Wardrobe.epub";
    let raw = std::fs::read(src).unwrap();
    let out_dir = "test_html";
    let _ = std::fs::create_dir(out_dir);
    println!("Dir ready");
    let archive = EpubArchive::from_bytes(&raw).unwrap();
    println!("Archive made");
    let book = Book::from_archive_lazy(archive, "No known title").unwrap();
    println!("Book made");
    for (i, spine_item) in book.spine().iter().enumerate() {
        let section = book.get_section(spine_item.index).unwrap();
        let html = section.processed_html;
        let path = format!("{}/{}.html", out_dir, i);
        std::fs::write(path, html.as_bytes());
    }
}
