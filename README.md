# TimeOS
## Features
Currently, TimeOS is only a simple UEFI program with a basic CLI.
## How to build
Run `cargo build` to build the TimeOS binary and `bash timeos-to-img.sh` to turn it into a bootable image.
## How to run
Flash the timeos.img file onto a USB drive and boot it on a UEFI system.
## Why I made this
I'm sick of every OS using AI in the kernel, and I really miss the polish of macOS from when I switched to Windows (and eventually Linux). I'm making this OS to hopefully solve both of these issues.
## How I made this
### Language & dependencies
This OS is written fully in Rust, with no external dependencies whatsoever. All UEFI features are implemented manually. I plan to keep it this way, as this project is meant to be similar to SerenityOS.
### Editor & AI
I use VSCode, and as such, I use GitHub Copilot's IntelliSense (text completion) features. I plan to eventually switch to VSCodium, which does not have these features by default. This OS never has and never will be assisted by agentic or autonomous AI coding, nor will it ever have large portions of AI-generated code.
## Contributing
Before making any sort of contribution, make sure to read CONTRIBUTING.md
### Pull requests
This project is currently not accepting pull requests since it is very early in development and I would like to get it to a semi-working state before allowing external code contributions. When it does, it will only be from a small, carefully selected group of people. This is to prevent AI contributions, or otherwise ambiguously licensed or low quality contributions.
### Issues
Feel free to submit issues, but keep in mind that this project is in very early development, so some issues may not apply at all in the near future, or I might decide to mark them as not planned if it doesn't align with my vision for TimeOS.
## Roadmap
- [x] Working EFI program
- [ ] Bootloader
- [ ] Microkernel
- [ ] Basic I/O
- [ ] Filesystem
### Non-technical
The following checklist is things that don't relate directly to the code of the project, but the project's branding and such.
- [ ] Logo
- [ ] Website
## Screenshots
(apologies for the low quality image, I don't have a capture card)
<img width="1600" height="1204" alt="image" src="https://github.com/user-attachments/assets/779ae93a-54ec-41b9-afef-5d3f886346c3" />
