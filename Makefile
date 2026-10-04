.PHONY: build-wasm

build-wasm:
	wasm-pack build crates/wasm --target web \
	  --out-dir ../../web/src/generated/wordsearch
