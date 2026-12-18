.PHONY: build test demo grafico serve assets check clean
export PATH := $(HOME)/.cargo/bin:$(PATH)
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1691 demo
grafico: build
	./bin/ara1691 grafico assets/grafico.svg
serve: build
	./bin/ara1691 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1691 grafico .grafico-check.svg && diff assets/grafico.svg .grafico-check.svg && rm -f .grafico-check.svg
	./bin/ara1691 demo > /dev/null
	./bin/ara1691 analyze exemplo/exemplo.json > /dev/null
clean:
	cargo clean
	rm -f .grafico-check.svg
