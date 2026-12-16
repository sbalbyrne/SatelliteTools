# If your GMAT is not on PATH, set the following to the location of your GMAT installation, or add GMAT to PATH
GMAT ?= GMAT.exe

START_FROM ?= 1

SCRIPTS := $(wildcard case_*.script)
RUN_TARGETS := $(addsuffix .run,$(SCRIPTS))

.PHONY: run $(RUN_TARGETS)

# Using `make run START_FROM=n` where n is a number within the bounds of the generated scripts, you can start from a specific instance
# To run a single script use `GMAT -r case_n.script`, optionally with `-x` to quit after completion and `-ns` to not have startup screen
# -m can be used to minimize

# Using the make -jN syntax can run multiple at a time, leave a quarter of cores clear

ifeq ($(strip $(SCRIPTS)),)
run:
	@echo "No case_*.script files found"; exit 1
else
run: $(RUN_TARGETS)

$(RUN_TARGETS): %.script.run: %.script
	@number="$<"; \
	number=$${number#case_}; \
	number=$${number%.script}; \
	if [ "$$number" -lt "$(START_FROM)" ]; then \
		echo "Skipping $<"; \
	else \
		echo "Running $<"; \
		"$(GMAT)" -x -ns -r "$<"; \
	fi
endif