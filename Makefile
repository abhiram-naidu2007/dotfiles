.PHONY: check hooks
check:
	@./check.sh
hooks:
	git config core.hooksPath .githooks
