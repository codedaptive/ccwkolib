export JIN := off
PYTHON =
MATURIN =
CARGO =
CARGO_HOME =
ARTIFACT_DIR =
BINDING_MANIFEST = crates/ccwkolib-python/Cargo.toml
FIXTURE =
WHEEL =
CCWKO_EXE =
MATURIN_VERSION = 1.9.4
SOURCE_MK := $(lastword $(MAKEFILE_LIST))

.PHONY: native-tool-check native-lock native-wheel native-import native-fixture native-parity-cli

need_abs = case "$($(1))" in /*) ;; *) echo "$@: set $(1)=<absolute path>" >&2; exit 2 ;; esac
need_exe = $(call need_abs,$(1)); [ -f "$($(1))" ] && [ -x "$($(1))" ] || { echo "$@: $(1) is not an executable file: $($(1))" >&2; exit 2; }
need_file = $(call need_abs,$(1)); [ -f "$($(1))" ] || { echo "$@: $(1) is not a file: $($(1))" >&2; exit 2; }
need_pin = "$(PYTHON)" -I -c 'import sys,tomllib; p=tomllib.load(open(sys.argv[1],"rb"))["dependencies"]["pyo3"]; sys.exit(0 if p.get("version")=="=0.30.1" and {"extension-module","abi3-py311"} <= set(p.get("features",[])) else sys.argv[2]+": expected PyO3 =0.30.1 with extension-module and abi3-py311")' "$(1)" "$@"
define need_cargo
[ -f "$(BINDING_MANIFEST)" ] || { echo "$@: binding manifest not found, set BINDING_MANIFEST=<Cargo.toml>: $(BINDING_MANIFEST)" >&2; exit 2; }; \
$(need_cargo_tools)
endef

define need_cargo_tools
$(call need_exe,CARGO); \
$(call need_abs,CARGO_HOME); \
[ -d "$(CARGO_HOME)" ] || { echo "$@: CARGO_HOME is not a staged folder: $(CARGO_HOME)" >&2; exit 2; }
endef

CARGO_ENV = env -u RUSTC CARGO="$(CARGO)" CARGO_HOME="$(CARGO_HOME)" CARGO_NET_OFFLINE=true \
	RUSTC_WRAPPER= RUSTC_WORKSPACE_WRAPPER= PATH="$$(dirname "$(CARGO)"):$$PATH"

define EXTERNAL_PROBE
import os, sys

target, caller, source = map(os.path.realpath, sys.argv[1:])
chain = lambda path: [path] if os.path.dirname(path) == path else [path] + chain(os.path.dirname(path))
checkout = next((path for path in chain(caller) if os.path.lexists(os.path.join(path, ".git"))), caller)
sys.exit(any(os.path.exists(path) and os.path.samefile(path, root) for path in chain(target) for root in (checkout, source)))
endef
export EXTERNAL_PROBE

define external_run
$(call need_abs,ARTIFACT_DIR); \
"$(PYTHON)" -I -c "$$EXTERNAL_PROBE" "$(ARTIFACT_DIR)" "$(CURDIR)" "$$(dirname "$(SOURCE_MK)")" \
	|| { echo "$@: ARTIFACT_DIR must be outside the caller checkout and the Makefile folder" >&2; exit 2; }; \
mkdir -p "$(ARTIFACT_DIR)"; \
run=$$(mktemp -d "$(ARTIFACT_DIR)/$@.XXXXXX")
endef

define NATIVE_PROBE
import email, hashlib, importlib.metadata, pathlib, platform, runpy, sys, sysconfig
import ccwkolib

wheel = pathlib.Path(sys.argv[1])
roots = {pathlib.Path(sysconfig.get_path(key)).resolve() for key in ("purelib", "platlib")}
origin = pathlib.Path(ccwkolib.__file__).resolve()
if not roots.intersection(origin.parents):
    sys.exit(f"import: ccwkolib came from outside the venv site-packages: {origin}")
dist = importlib.metadata.distribution("ccwkolib")
if pathlib.Path(dist.locate_file("")).resolve() not in roots or {dist.version, ccwkolib.__version__} != {"0.1.0"}:
    sys.exit(f"import: need ccwkolib==0.1.0 in the venv, got {dist.version} (module {ccwkolib.__version__}) at {dist.locate_file('')}")
print("python:", sys.version.replace("\n", " "))
print("runtime:", platform.python_implementation(), sys.implementation.cache_tag)
print("machine:", platform.system(), platform.machine())
print("wheel:", wheel)
print("sha256:", hashlib.sha256(wheel.read_bytes()).hexdigest())
print("tags:", ", ".join(email.message_from_string(dist.read_text("WHEEL")).get_all("Tag")))
print("origin:", origin)
print("module version:", ccwkolib.__version__)
print("version:", dist.version, flush=True)
if len(sys.argv) > 2:
    sys.argv = sys.argv[2:]
    print("fixture:", sys.argv[0], flush=True)
    runpy.run_path(sys.argv[0], run_name="__main__")
endef
export NATIVE_PROBE

define run_import
@set -eu; \
$(call need_exe,PYTHON); \
$(call need_file,WHEEL); \
$(external_run); \
"$(PYTHON)" -I -m venv "$$run/venv"; \
PIP_CONFIG_FILE=/dev/null "$$run/venv/bin/python" -I -m pip --isolated --disable-pip-version-check --no-cache-dir \
	install --no-index --no-deps "$(WHEEL)"; \
mkdir "$$run/cwd"; \
cd "$$run/cwd"; \
$(2) "$$run/venv/bin/python" -I -c "$$NATIVE_PROBE" "$(WHEEL)" $(1)
endef

native-tool-check:
	@set -eu; \
	$(call need_exe,PYTHON); \
	$(call need_exe,MATURIN); \
	got=$$("$(MATURIN)" --version); \
	[ "$$got" = "maturin $(MATURIN_VERSION)" ] || { echo "$@: need maturin $(MATURIN_VERSION), got: $$got" >&2; exit 2; }; \
	echo "$$got"; \
	"$(PYTHON)" -I -c 'import platform,sys; print("python:", platform.python_version()); print("runtime:", platform.python_implementation(), sys.implementation.cache_tag); print("machine:", platform.system(), platform.machine())'

native-lock:
	@set -eu; \
	$(call need_exe,PYTHON); $(need_cargo); "$(PYTHON)" -I -c 'import os,pathlib,sys; r=pathlib.Path.cwd().resolve(); m=sys.argv[1]; sys.exit(any(os.path.lexists(p/".git") for p in (r,*r.parents)) or ".." in m.split("/") or not all(pathlib.Path(os.path.realpath(f)).is_relative_to(r) for f in (m,"Cargo.toml","Cargo.lock")))' "$(BINDING_MANIFEST)" || { echo "$@: run in a non-Git candidate holding BINDING_MANIFEST (no ..), Cargo.toml and Cargo.lock: $(BINDING_MANIFEST)" >&2; exit 2; }; $(call need_pin,$(BINDING_MANIFEST)); \
	ws=$$($(CARGO_ENV) "$(CARGO)" locate-project --workspace --message-format plain --manifest-path "$(BINDING_MANIFEST)"); [ "$$ws" = "$(CURDIR)/Cargo.toml" ] || { echo "$@: workspace root must be $(CURDIR)/Cargo.toml, got: $$ws" >&2; exit 2; }; \
	$(CARGO_ENV) "$(CARGO)" update --workspace --offline --manifest-path "$(BINDING_MANIFEST)"

native-wheel: native-tool-check
	@set -eu; \
	$(need_cargo); $(call need_pin,$(BINDING_MANIFEST)); \
	$(external_run); \
	$(CARGO_ENV) CARGO_TARGET_DIR="$$run/target" "$(MATURIN)" build --locked --offline \
		--manifest-path "$(BINDING_MANIFEST)" --interpreter "$(PYTHON)" --out "$$run/wheel"; \
	set -- "$$run"/wheel/*.whl; \
	[ $$# -eq 1 ] && [ -f "$$1" ] || { echo "$@: expected exactly one wheel in $$run/wheel" >&2; exit 1; }; \
	echo "WHEEL=$$1"

native-parity-cli:
	@set -eu; \
	$(call need_exe,PYTHON); \
	$(need_cargo_tools); \
	$(external_run); \
	$(CARGO_ENV) CARGO_TARGET_DIR="$$run/target" "$(CARGO)" build --locked --offline \
		--manifest-path "$(CURDIR)/Cargo.toml" -p ccwko --bin ccwko; \
	exe="$$run/target/debug/ccwko"; \
	[ -f "$$exe" ] && [ -x "$$exe" ] || { echo "$@: build left no executable at $$exe" >&2; exit 1; }; \
	echo "CCWKO_EXE=$$exe"

native-import:
	$(call run_import,)

native-fixture:
	@$(call need_file,FIXTURE); $(call need_exe,CCWKO_EXE)
	$(call run_import,"$(FIXTURE)",CCWKO_EXE="$(CCWKO_EXE)")
