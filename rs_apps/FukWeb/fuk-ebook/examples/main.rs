fn main() {
    println!("Startup");
    let path = "/home/danielh/Shared/GeneralShared/Projects/BookEncode/test_books/The Lion, The Witch and the Wardrobe.epub";
    let data = std::fs::read(path).unwrap();
    println!("Ebook loaded");
    let book = match fuk_ebook::fuk_from_ebook_bytes(&data) {
        Some(book) => {
            println!("Book parsed");
            book.encode();
            println!("Book encoded");
            book
        },
        None => {
            println!("Fail!");
            return;
        }
    };
    println!("Title: {}", book.title);
    for (i, section) in book.sections.iter().enumerate() {
        println!(" - {}: {}", i+1, section.title);
    }
}
