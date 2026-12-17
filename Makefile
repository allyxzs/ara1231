.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1231 demo
serve: build
	./bin/ara1231 serve
grafico: build
	./bin/ara1231 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1231 grafico /tmp/ara1231-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1231-grafico-check.svg
	./bin/ara1231 demo > /dev/null
	./bin/ara1231 diagnose exemplo/linha.json > /dev/null
clean:
	cargo clean
