# mathwall: the math art scenes, drawn by the graphics card into a picture file. rice uses it for
# stills of a scene (mathwall --snapshot). EGL surfaceless: no display needed. Needs libegl-dev, libgl-dev.
#   make install   -> ~/.local/bin/mathwall
CFLAGS ?= -O3 -march=native -flto -fstack-protector-strong -Wall -Wextra
all: mathwall
mathwall: mathwall.c
	$(CC) $(CFLAGS) -o $@ $< -lEGL -lOpenGL -lm
install: all
	install -D -m755 mathwall $(HOME)/.local/bin/mathwall
clean:
	rm -f mathwall
.PHONY: all install clean
