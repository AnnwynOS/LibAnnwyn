.PHONY: build check clean

TARGET:= x86_64-aster-user
TARGET_JSON:= ./x86_64-aster-user.json

build:
	cargo build --release \
		--target $(TARGET_JSON) \
		-Z build-std=core \
		-Z build-std-features=compiler-builtins-mem \
		-Z json-target-spec

check:
	cargo check \
		--target $(TARGET_JSON) \
		-Z build-std=core \
		-Z json-target-spec

clean:
	cargo clean