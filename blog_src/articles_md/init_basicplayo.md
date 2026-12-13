---
title: "Initial project summary: BasicPlayo"
date: 2026-12-13
groups: BasicPlayo, hardware, software, mcu
---

## Project goal

BasicPlayo is a handheld device designed to do 2 things:

 1. Play music
 2. Read eBooks

While I have access to more music now than I ever could have previously, I have less patience to look for, explore and curate what I actually listen to. The peak of my enjoyment for listening to music was when I was curating my library for what could fit on my iPod, and I miss that. 

While a smart-phone is (probably) going to be able to do *anything* better than I can achieve on a cheap MCU, I love minimalist/dumb devices which only do 1 thing (or I guess in this case, 2 things). In a world which is constantly speeding up, I want to slow down and enjoy these things. Plus, the *making* of a device is enjoyable as well.

I\'ve also had an eReader for a few years now and I love having access to hundreds of books in a pocket size device. The e-ink display makes it incredibly power efficient so I\'ve never had to worry about it dying on me, and the optional backlight means I can still read comfortably in low-light conditions. And while my device *is running Android*, it\'s never screaming for my attention, and is really only good for reading. In reality, it *is* probably the perfect device for this purpose, and I don\'t see this replacing my eReader *at home*. But I\'ve rarely felt like taking my eReader out with me (despite its portability), which is where I see a smaller, lightweight alternative working well.

## Project status

I\'ve created a first prototype, which uses a full-fat ESP32 dev board, a large volume knob, micro-sd   card and e-paper display.

![First prototype playing music](/assets/blog/init_basicplayo/playing.JPG)

It plays music from folder-defined playlists (strictly MP3s at this stage), and works as an eReader (for a custom format I\'ll explain later -- it's a basically a glorified TXT).

![First prototype reading books. It\'s one of the Starcraft books... don't judge me](/assets/blog/init_basicplayo/reading.JPG)

While it\'s still very clunky at this stage, it\'s genuinely growing to be a device I use on a daily basis. The large volume knob is incredibly satisfying, I\'ve found myself wanting to read on it when I\'ve been out and about, and the low power-consumption has kept it alive despite the tiny battery inside.

![The large volume knob is very satisfying](/assets/blog/init_basicplayo/volume.JPG)

![Sleepin\'](/assets/blog/init_basicplayo/sleeping.JPG)

## Future plans

### Custom PCB

The prototype uses multiple discrete boards hardwired and stuffed into the smallest possible case that fits everything. While this \"works\" (in some sense of the word), it was such a pain the first time, I essentially refused to ever do it again. I used this opportunity to learn PCB design and started using KiCAD.

I\'ve designed a test-PCB, with all the components in there own section for independent testing. I have the parts ordered and will start testing everything and preparing for the next version.

![Test PCB](/assets/blog/init_basicplayo/pcb.JPG)

Because this is a test PCB, I\'ve spread out all the component, and added a lot of headers, hence it\'s actually longer and taller than the hardwired prototype. Once I\'ve confirmed everything is working I can start to optimize the space.

It features the battery management system (charging and regulation), USB-to-serial conversion, DAC, mico-SD card, volume knob, and buttons -- all on a single PCB.

### Faster Codebase

Because of the limitations of the ESP32 I have, there\'s very little space for buffering audio. Hence, if there\'s music playing, *while* a book is being read, turning the page causes a little stutter. That\'s only one example of the issues, but there\'s a lot of optimization and architecturaly  changes I will need to make.

### Bluetooth Headphones

This is something I\'d love to setup but no idea of the practicality of it and am not holding out hope. It\'s also the reason why I\'ve chosen to only support the original ESP32, as opposed to the more common variants such as the S3. The original, as far as I can tell, is the ONLY ESP32 variant to support Bluetooth Classic (i.e., the only *useful* Bluetooth). Despite all the marketing for the other boards \"fully featuring Bluetooth\", they **only** support BLE. There *are* BLE based audio protocols out now, but only the latest ESP32 (the C6?) supports it, and I doubt theres backwards compatibility  with old headphones setup for Bluetooth Classic.

## Source code

The project uses the Rust ESP32 toolchain. I *will* open-source the project eventually, but I needed to include manual patches for a number of other projects just to get this to work (but also don\'t suspect they will be useful to upstream), so I\'m trying to find the most approachable way to make those available.

Additionally, once the hardware kinks have been ironed out, I will open-source that information as well. I'm still in the learning stage for PCB design though, so take everything with caution.
