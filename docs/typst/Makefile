TYPST := typst
OUT_DIR := ../pdf

SRCS := bash.typ keyboard.typ git.typ nvim.typ i3-survival.typ
PDFS := $(patsubst %.typ,$(OUT_DIR)/%.pdf,$(SRCS))

.PHONY: all clean

all: $(PDFS)

$(OUT_DIR)/%.pdf: %.typ template.typ
	@mkdir -p $(OUT_DIR)
	$(TYPST) compile $< $@

clean:
	rm -rf $(OUT_DIR)
