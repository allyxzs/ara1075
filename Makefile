.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1075 demo
serve: build
	./bin/ara1075 serve
grafico: build
	./bin/ara1075 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1075 grafico /tmp/ara1075-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1075-grafico-check.svg
	./bin/ara1075 demo > /dev/null
	./bin/ara1075 analyze exemplo/pontes.json > /dev/null
clean:
	cargo clean
