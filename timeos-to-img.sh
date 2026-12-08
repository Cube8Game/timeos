# Remove any previous image
rm -f timeos.img

# Create a 64 MB disk image (increase this if TimeOS grows larger)
truncate -s 64M timeos.img

# Create a GPT partition table with one EFI System Partition
sgdisk -o \
  -n 1:2048: \
  -t 1:EF00 \
  timeos.img

# Attach the image as a loop device and scan for its partition
loopdev=$(sudo losetup --find --show --partscan timeos.img)
trap 'sudo umount /mnt/efi 2>/dev/null || true; sudo losetup -d "$loopdev" 2>/dev/null || true' EXIT
sudo udevadm settle

# Format the EFI System Partition as FAT32
sudo mkfs.vfat -F 32 "${loopdev}p1"

# Mount the partition
sudo mkdir -p /mnt/efi
sudo mount "${loopdev}p1" /mnt/efi

# Make the standard UEFI removable-media boot path and copy the boot file
sudo mkdir -p /mnt/efi/EFI/BOOT
sudo cp target/x86_64-unknown-uefi/release/timeos.efi \
  /mnt/efi/EFI/BOOT/BOOTX64.EFI

# Unmount the partition and detach the loop device
sudo umount /mnt/efi
sudo losetup -d "$loopdev"
trap - EXIT
