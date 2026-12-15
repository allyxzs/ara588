# ARA 588 — Ciclismo
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara588 demo

serve: build
	./bin/ara588 serve

grafico: build
	./bin/ara588 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara588 grafico /tmp/grafico-588.svg
	diff assets/grafico.svg /tmp/grafico-588.svg

clean:
	cargo clean
