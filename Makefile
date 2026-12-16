PV_VERSION := 0.78.0
PV ?= pv
RECIPE ?= 01-style-lock
IN ?= recipes/$(RECIPE)/good.json
SHAPES ?= recipes/$(RECIPE)/shapes.yaml
OUT := .out
export PV

.PHONY: check gate setup pin fmt lint test contract frames clean

# Judge one file:  make check RECIPE=05-beat-edit IN=my-edit.json
check:
	@mkdir -p $(OUT)
	@cargo run -q --locked --bin facts -- $(RECIPE) $(IN) > $(OUT)/$(RECIPE).nt
	@$(PV) shape-validate $(OUT)/$(RECIPE).nt --shapes $(SHAPES)

# Everything CI runs.
gate: pin fmt lint test contract

setup:
	cargo install aprender-contracts-cli --version $(PV_VERSION) --locked

pin:
	@$(PV) --version | grep -qF 'pv $(PV_VERSION) ' || { echo "need pv $(PV_VERSION): make setup"; exit 1; }
fmt:
	cargo fmt --check
lint:
	cargo clippy --locked --all-targets -- -D warnings
test:
	cargo test --locked
contract:
	$(PV) validate contracts/cookbook-gate-v1.yaml

# Repaint the test frames of recipe 04. The result must match what is committed.
frames:
	cargo run -q --locked --example paint_frames -- recipes/04-look-check/frames

clean:
	rm -rf $(OUT) target
