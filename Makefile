CARGO ?= cargo
TIER = $(or $(strip $(GROUP)),$(filter unit integration validation all,$(CLASS)),unit)
TING_DIR = $(CURDIR)/.ccting
.PHONY: check clippy test-one test clean tingclean

kind_args = $(if $(filter unit,$(1)),--lib,$(if $(filter integration,$(1)),--test *,$(if $(filter validation,$(1)),--features ccwko/validation --test validation_*,$(if $(filter all,$(1)),--features ccwko/validation --lib --test *,BAD))))

define run_counted
	@set -f; args="$(2)"; case "$$args" in *BAD*) echo "$(1): unknown tier, use unit, integration, validation or all"; exit 2 ;; esac; \
	out=$$($(CARGO) test --offline $$args $(CARGO_TEST_ARGS) 2>&1); rc=$$?; printf '%s\n' "$$out"; \
	[ $$rc -eq 0 ] || exit $$rc; \
	n=$$(printf '%s\n' "$$out" | sed -n 's/^test result: ok\. \([0-9][0-9]*\) passed.*/\1/p' | awk '{s+=$$1} END {print s+0}'); \
	[ "$$n" -gt 0 ] || { echo "$(1): no test ran"; exit 1; }; \
	echo "$(1): $$n passed"
endef

check:
	$(CARGO) clippy --offline --workspace --all-targets -- -D warnings

clippy: check

test-one:
	@test -n "$(DIR)" || { echo "test-one: set DIR"; exit 2; }
	@case "$(DIR)" in .|crates|crates/|crates/*) ;; *) echo "test-one: DIR must be ., crates or crates/<crate>"; exit 2 ;; esac
	$(call run_counted,test-one,$(if $(filter . crates crates/,$(DIR)),--workspace,-p $(word 2,$(subst /, ,$(DIR)))) $(call kind_args,$(TIER)))

test:
	$(call run_counted,test,--workspace $(call kind_args,$(TIER)))

clean:
	@if [ ! -d "$(CURDIR)/target" ] || [ -L "$(CURDIR)/target" ]; then echo "clean: no build output owned by $(CURDIR); nothing removed"; exit 0; fi; \
	env -u CARGO_TARGET_DIR $(CARGO) clean --manifest-path "$(CURDIR)/Cargo.toml"

tingclean:
	@if [ ! -d "$(TING_DIR)" ] || [ -L "$(TING_DIR)" ]; then echo "tingclean: no Ting index owned by $(CURDIR); nothing removed"; exit 0; fi; \
	if command -v ccting >/dev/null 2>&1; then ccting project remove "$(CURDIR)" >/dev/null 2>&1 || true; fi; \
	cd "$(TING_DIR)" || exit 1; n=0; bytes=0; \
	for f in ccting.db ccting.db-shm ccting.db-wal ccting-search*.db ccting-search*.db-shm ccting-search*.db-wal; do \
		[ -f "$$f" ] && [ ! -L "$$f" ] || continue; \
		b=$$(wc -c < "$$f"); rm -f "$$f" || exit 1; n=$$((n + 1)); bytes=$$((bytes + b)); \
	done; \
	echo "tingclean: removed $$n Ting files from $(TING_DIR), $$bytes bytes reclaimed"
