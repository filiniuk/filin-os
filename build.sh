echo "Preparing build"
rm -rf ./build
mkdir -p ./build

echo "Building"
i686-elf-as ./src/boot.s -o ./build/boot.o
i686-elf-gcc -c ./src/kernel.c -o ./build/kernel.o -std=gnu99 -ffreestanding -O2 -Wall -Wextra
i686-elf-gcc -T ./src/linker.ld -o ./build/filinos -ffreestanding -O2 -nostdlib ./build/boot.o ./build/kernel.o -lgcc

if grub-file --is-x86-multiboot ./build/filinos; then
  echo multiboot confirmed
else
  echo the file is not multiboot
fi

echo "Building ISO"
mkdir -p ./build/isodir/boot/grub
cp ./build/filinos ./build/isodir/boot/filinos
cp ./src/grub.cfg ./build/isodir/boot/grub/grub.cfg
grub-mkrescue -o ./build/filinos.iso ./build/isodir