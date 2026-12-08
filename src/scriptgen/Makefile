# If your GMAT is not on PATH, set the following to the location of your GMAT installation, or add GMAT to PATH
GMAT ?= GMAT.exe

.PHONY: run

START_FROM ?= 1

# Using `make run START_FROM=n` where n is a number within the bounds of the generated scripts, you can start from a specific instance
# To run a single script use `GMAT -r case_n.script`, optionally with `-x` to quit after completion and `-ns` to not have startup screen
run:
	@set -e; \
	for script in case_*.script; do \
		[ -f "$$script" ] || { echo "No case_*.script files found"; exit 1; }; \
		number=$${script#case_}; \
		number=$${number%.script}; \
		if [ "$$number" -lt "$(START_FROM)" ]; then continue; fi; \
		echo "Running $$script"; \
		"$(GMAT)" -x -ns -r "$$script"; \
	done