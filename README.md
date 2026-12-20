# TimeOS
## Features
Currently, TimeOS is only a simple UEFI program with a basic CLI.
## How to run
Flash the timeos.img file onto a USB drive and boot it on a UEFI system.
## Why I made this
I'm sick of every OS using AI in the kernel, and I really miss the polish of macOS from when I switched to Windows (and eventually Linux). I'm making this OS to hopefully solve both of these issues.
## How I made this
### Language & frameworks
This OS is written fully in Rust, with no external dependencies whatsoever. All UEFI features are implemented manually
### Editor & AI
I use VSCode, and as such, I use GitHub Copilot's IntelliSense (text completion) features. I plan to eventually switch to VSCodium, which does not have these features by default. This OS never has and never will be assisted by agentic or autonomous AI coding, nor will it ever have large portions of AI-generated code.
## Contributing
This project is currently not accepting contributions. When it does, it will only be from a small, carefully selected group of people.
## Roadmap
- [x] Working EFI program
- [ ] Bootloader
- [ ] Microkernel
- [ ] Basic I/O
- [ ] Filesystem
## Screenshots
(apologies for the low quality image, I don't have a capture card)
<img width="1600" height="1093" alt="image" src="https://github.com/user-attachments/assets/cfc4bb2c-f697-4b57-ab37-2c34a6013374" />
