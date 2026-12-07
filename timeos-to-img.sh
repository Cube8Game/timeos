# Cleanup
rm timeos.img
# Make bootable image
dd if=/dev/zero of=timeos.img bs=1048576 count=16 # This will need to be increased if TimeOS becomes larger than 16MB.
mkfs.vfat -F 32 timeos.img
# Mount the image as a loop drive
mkdir -p /mnt/efi
sudo mount -o loop timeos.img /mnt/efi
# Make EFI directories and bootable file
sudo mkdir -p /mnt/efi/EFI/BOOT
sudo cp target/x86_64-unknown-uefi/release/timeos.efi /mnt/efi/EFI/BOOT/BOOTX64.EFI
# Unmount loop drive from the system
sudo umount /mnt/efi
