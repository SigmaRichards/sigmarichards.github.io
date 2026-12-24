const PATH_EPUB : &str = "/home/danielh/Shared/GeneralShared/Projects/BookEncode/test_books/The Lion, The Witch and the Wardrobe.epub";
const PATH_PDF  : &str = "/home/danielh/Shared/GeneralShared/jobapplications/Resume/build/main/main.pdf";
const PATH_MOBI : &str = "/home/danielh/Calibre Library/Brandon Sanderson/The Way of Kings (The Stormlight Archive, Book 1) (4)/The Way of Kings (The Stormlight Archive, - Brandon Sanderson.mobi";

fn load_and_show_sections(path: &str){
    let data = std::fs::read(path).unwrap();
    println!("Ebook loaded: {}", path);
    let book = match fuk_ebook::convert_to_fuk(&data) {
        Ok(book) => {
            println!(" - parsed");
            book.encode();
            println!(" - encoded");
            book
        },
        Err(e) => {
            println!(" - failed to parse: {}", e);
            return;
        }
    };
    println!(" - Title: {}", book.title);
    println!(" - Sections: {}", book.sections.len());
    for (i, section) in book.sections.iter().enumerate() {
        println!(" - - {}: {}", i+1, section.title);
    }
}

fn main() {
    load_and_show_sections(PATH_EPUB);
    load_and_show_sections(PATH_MOBI);
    load_and_show_sections(PATH_PDF);
}
