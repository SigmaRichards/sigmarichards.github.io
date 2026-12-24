## Projects

### Texboy

Tool to assist in the various parts of managing a LaTeX document/project. Essentially a python script which manages multiple other latex tools (latexmk, latexpand, latexdiff, git, ...), I developed this slowly over the course of my PhD as I started wanting different functions automated. Originally started out as a Makefile, but I ended up wanting to fine-tune a lot of the functionality with configuration files.

Single command document building, multiple build targets which can be dependent one-another, calculates diffs and highlights changes between git versions, embedded LaTeX macros so you can embedded git hashes and tags directly into the document, and single command directory initialization with a minimal working example.

Check it out here: <https://github.com/SigmaRichards/texboy>

### Other Larger Projects

These projects I will eventually add more information for.

 - **ESP32-based VPet**: *more info coming*
 - **BasicPlayo**: ESP32/Rust-based MP3 blayer and eReader. More info [here](/blog/group/BASICPLAYO.html)
 - **RsCalc2040**: RP2040/Rust-based scientific calculator. *more info coming*
 - **Project Ball**: Tech-demo/test-project to implement MMO server and game architecture. Combines Rust and Godot. *more info coming*

### Silly Programs

 - **Image2PrimeASCII**: converts an image into an ASCII-art representation using only digits (0-9), then finds the next closest prime. I've since re-written this in Haskell which is significantly improved, but I've seemed to misplaced the source.
 - **DF2Font**: Python script which converts dwarf-fortress tilesets into font files for use in TEXT mode. As of writing, the latest STEAM version of Dwarf Fortress doesn't support TEXT mode so cannot be run in a terminal, so this is only applicable for those few of us who play older version of the game in a terminal emulator. Source [here](https://github.com/SigmaRichards/DF2Font).
 - **PNGEncoder**: encoder which embeds arbitrary binary data into PNG images. Not encrypted, and no error correction, so purely for obfuscation/fun. I originally thought it would be funny to embed the entire game of Morrowind into Morrowind wallpapers. Source [here](https://github.com/SigmaRichards/binary2png-encoder).
