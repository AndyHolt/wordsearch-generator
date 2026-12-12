.PHONY: build-wasm test-wasm install-web build-web dev prek

build-wasm:
	wasm-pack build crates/wasm --target web \
	  --out-dir ../../web/src/generated/wordsearch

test-wasm:
	cargo test --workspace --locked

install-web:
	cd web && pnpm install --frozen-lockfile

build-web: build-wasm
	cd web && pnpm build

dev: build-wasm
	cd web && pnpm dev

prek:
	prek -a
