fn main() {
    println!("Startup");
    let data = std::fs::read("../../BookEncode/test_books/I Shall Seal the Heavens (G_ (Z-Library).epub").unwrap();
    println!("Ebook loaded");
    match fuk_ebook::fuk_from_ebook_bytes(&data) {
        Some(book) => {
            println!("Book parsed");
            let _ = book.encode();
            println!("Book encoded");
        },
        None => {
            println!("Fail!");
        }
    }
}
