CC = GCC
CC64 = D:/Tools/llvm-mos/bin/mos-c64-clang.bat
VICE = D:/Tools/llvm-mos/bin/mos-c64-clang.bat
PET = D:/Tools/llvm-mos/bin/mos-pet-clang.bat
C128 = D:/Tools/llvm-mos/bin/mos-c128-clang.bat
CLANG = CLANG
EMCC = emcc
ATARI8 = D:/Tools/llvm-mos/bin/mos-atari8-dos-clang.bat
AMIGA = C:\Users\petar\.vscode\extensions\bartmanabyss.amiga-debug-1.8.2\bin\win32\opt\bin\m68k-amiga-elf-gcc
AMIGA_STD = C:\Users\petar\.vscode\extensions\job.amiga-debug-job-1.8.3\bin\win32\13.2\opt\bin\m68k-amiga-elf-gcc
AMIGA_WSL = /opt/amiga/bin/m68k-amigaos-gcc
CFLAG = -02
AMIGA_FLAGS1 = -O2 -Wall -fomit-frame-pointer -m68000

AMIGA_STD_INC = C:/Users/petar/.vscode/extensions/job.amiga-debug-job-1.8.3/bin/win32/13.2/opt/m68k-amiga-elf/sys-include
AMIGA_STD_LIB = C:/Users/petar/.vscode/extensions/job.amiga-debug-job-1.8.3/bin/win32/13.2/opt/m68k-amiga-elf/lib
AMIGA_FLAGS_1 = -O2 -Wall -fomit-frame-pointer -m68000 
AMIGA_FLAGS_2 = -I$(AMIGA_STD_INC) -L$(AMIGA_STD_LIB) -lclib2

$(info Platform: $(PLATFORM))

all: c64

main.prg:
	$(info test)
	$(CC) main.c -o main.exe

c64:
	$(CC64) main.c -DPLATFORM_C64 -o main.prg
vice:
	$(VICE) src/main.c -DPLATFORM_C64 -o build/MijnComputer.prg

pet:
	$(PET) src/main.c -DPLATFORM_PET -o target/pet/main.prg

c128:
	$(C128) src/main.c -DPLATFORM_C128 -o target/c128/main.prg

atari:
	$(ATARI8) src/main.c -DPLATFORM_ATARI -o target/atari8/main.xex


clang: src/main.c
	$(CC) ./src/main.c -o target/clang/main.exe

web: src/main.c
	$(EMCC) $(CFLAGS) src/main.c -o target/web/hello.html

amiga:
#	$(AMIGA_STD) $(AMIGA_FLAGS) -DPLATFORM_AMIGA src/main.c  -L$(AMIGA_STD_LIB) -lclib2 -o target/amiga/main.elf
#	$(AMIGA_STD) $(AMIGA_FLAGS_1) -DPLATFORM_AMIGA src/main.c $(AMIGA_FLAGS_2)  -o target/amiga/main.elf
	$(AMIGA_WSL) $(AMIGA_FLAGS_1) -DPLATFORM_AMIGA src/main.c $(AMIGA_FLAGS_2)  -o target/amiga/main.elf

clean:
	rm -f main.prg
	rm -f build/*.prg*
