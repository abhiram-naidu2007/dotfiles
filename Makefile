.PHONY: check e2e hooks
check:
	@./check.sh
e2e:
	@python3 -I tests/nvim/e2e.py
	@python3 -I tests/desktop/e2e.py
	@python3 -I tests/desktop/niri_e2e.py
hooks:
	git config core.hooksPath .githooks
