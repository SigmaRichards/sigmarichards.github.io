## [FUK Converter](/fukconverter)

Converts various eBook formats into my custom eBook format `FUK` -- used by the BasicPlayo. The format is mostly just the chapters embedded in plaintext, but designed to make navigating from a readable/seekable file handle easier without just loading the full text into memory. Therefore, reading from this format only requires slightly more overhead as compared to a TXT, but also allows for handling titles/chapter names separately. Written in Rust.

## [FUK Editor](/fukeditor)

Loads eBooks from the `FUK` format into a browser-based editor to quickly scan for conversion/formatting errors. Written in Rust.

## [EDF 4.1 Weapon Checklist](/edf4checklist)

Weapon checklist for the game *Earth Defense Force 4.1*. Uses local-storage to persist the checklist over many sessions. Written in Rust.

## [Live KaTeX Renderer](/krender)

On-demand rendering of KaTeX expressions (provided they're syntactically correct). For my use cases, I haven't noticed any differences to LaTeX so this is what I use when I'm preparing equations and want to make sure they're rendering correctly. Written in elm.

## [Morrowind Potion Finder](/potions)

Helps with potion crafting in Morrowind. Given a set of desired effects in the potion, gives possible ingredient combinations to get those effects, as well as tells you which merchants sell those ingredients (and how many). Written in elm.

## [Rational Convergents Calculator for Pi](/piconvergents)

Test app I used to learn elm which calculates rational approximations of pi from a convergent sequence. The sequence is derived from a continued fraction. Written in elm.
