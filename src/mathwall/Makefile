# mathwall: the math art scenes, drawn by the graphics card. rice uses it for stills of a scene
# (mathwall --snapshot), through Xwayland. Needs libgl-dev, libx11-dev, libxext-dev.
#   make install   -> ~/.local/bin/mathwall
CFLAGS ?= -O3 -march=native -flto -fstack-protector-strong -Wall -Wextra
all: mathwall
mathwall: mathwall.c
	$(CC) $(CFLAGS) -o $@ $< -lGL -lX11 -lXext -lm
install: all
	install -D -m755 mathwall $(HOME)/.local/bin/mathwall
clean:
	rm -f mathwall
.PHONY: all install clean
