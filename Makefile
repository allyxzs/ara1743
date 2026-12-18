.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1743 demo
serve: build
	./bin/ara1743 serve
grafico: build
	./bin/ara1743 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1743 grafico /tmp/ara1743-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1743-grafico-check.svg
	./bin/ara1743 demo > /dev/null
	./bin/ara1743 plan exemplo/problems.json > /dev/null
clean:
	cargo clean
