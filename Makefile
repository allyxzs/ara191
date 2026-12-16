# ARA 191 — Xadrez Essencial (Rust, sem crates externas)
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara191 demo

grafico: build
	./bin/ara191 grafico assets/grafico.svg

serve: build
	./bin/ara191 serve

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara191 grafico /tmp/ara191-grafico-check.svg
	diff assets/grafico.svg /tmp/ara191-grafico-check.svg
	./bin/ara191 demo > /dev/null
	./bin/ara191 analisar exemplo/posicao.json > /dev/null
	./bin/ara191 mate "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1" > /dev/null

clean:
	cargo clean
