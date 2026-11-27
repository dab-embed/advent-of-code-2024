SRC_DIR = src
INPUT_RS = $(SRC_DIR)/main.rs
INPUT = input.txt

target: $(INPUT_RS)
	cargo build

.PHONY: run
run: target
	cargo run $(INPUT)