SHELL := /bin/bash

.PHONY: validate test wallpaper run install

validate:
	python3 scripts/validate.py
	@for script in scripts/*.sh; do bash -n "$$script"; done

test: validate
	python3 -m unittest discover -s tests -v

wallpaper:
	python3 scripts/generate_wallpaper.py --output assets/aero-wallpaper.png

run:
	./scripts/run.sh

install:
	./scripts/install.sh
