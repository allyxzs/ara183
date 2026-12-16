.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara183 demo

grafico: build
	./bin/ara183 grafico assets/grafico.svg

serve: build
	./bin/ara183 serve

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara183 grafico /tmp/ara183-grafico-check.svg
	diff assets/grafico.svg /tmp/ara183-grafico-check.svg
	./bin/ara183 demo > /dev/null
	./bin/ara183 recomendar exemplo/tarefa.json > /dev/null

clean:
	cargo clean
