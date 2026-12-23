.PHONY: check e2e hooks
check:
	@./check.sh
e2e:
	@python3 -I tests/nvim/e2e.py
	@python3 -I tests/desktop/niri_e2e.py
	@python3 -I tests/desktop/keys_e2e.py
	@python3 -I tests/desktop/settings_smoke.py
	@python3 -I tests/desktop/settings_sound.py
hooks:
	git config core.hooksPath .githooks
