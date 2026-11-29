# Mortar workspace targets: test-one, test-group, check, test, accept and script-test. A make file named in MAKEFILES may add
# its own targets beside them.
CARGO ?= cargo
# Every test runs git against throwaway repositories only, so no developer's or machine's git config reaches it
# (a global core.hooksPath or commit.gpgsign would change what the tests see). Set for every target and inherited by
# the git ccvcslib starts, which keeps these two (Wuji step 2: gitio has no per-call environment to set them).
export GIT_CONFIG_GLOBAL := /dev/null
export GIT_CONFIG_NOSYSTEM := 1
# Nor does the identity of whoever runs make: git prefers these variables to the throwaway repository's own config.
unexport GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_AUTHOR_DATE GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL GIT_COMMITTER_DATE
.PHONY: test-one test-group check test accept script-test

# Three test groups: GROUP=unit (default), integration or validation; scripts/test_one.sh says what each runs.
GROUP ?= unit
test-one:
	@CARGO="$(CARGO)" CARGO_TEST_ARGS="$(CARGO_TEST_ARGS)" sh "$(CURDIR)/scripts/test_one.sh" "$(DIR)" "$(GROUP)"

test-group:
	@rc=0; for d in crates/*/; do [ -f "$$d/Cargo.toml" ] || continue; \
	  CARGO="$(CARGO)" sh "$(CURDIR)/scripts/test_one.sh" "$${d%/}" "$(GROUP)" || rc=1; \
	done; exit $$rc

check:
	$(CARGO) check --workspace --all-targets

# Checks test_one.sh's path handling (scripts/test_one_tests.sh); calls no cargo and runs no test.
script-test:
	@sh "$(CURDIR)/scripts/test_one_tests.sh"

test:
	@$(MAKE) --no-print-directory test-group GROUP=$(GROUP)

# The acceptance drive, on throwaway repositories: builds every binary of the cli package (mortar and mr), runs
# the cli package's ignored tests in the test target accept (crates/cli/tests/accept) one at a time, and prints the
# report found at $(ACCEPT_REPORT). ACCEPT_AGENT, ACCEPT_MOOT_COPY and ACCEPT_TEAMS pass through from the environment
# for the drive to read; a step whose variable is unset is reported as not run. ACCEPT_TEAMS is the folder of team
# manifests the disk step reads the registered repositories from: no default, and with ACCEPT_MOOT_COPY set and
# ACCEPT_TEAMS unset the disk step fails. Exits with cargo test's status.
ACCEPT_REPORT ?= $(CURDIR)/target/accept/report.txt
accept:
	$(CARGO) build -p cli --bins
	@mkdir -p "$(dir $(ACCEPT_REPORT))"; rm -f "$(ACCEPT_REPORT)"
	@rc=0; ACCEPT_REPORT="$(ACCEPT_REPORT)" $(CARGO) test -p cli --test accept -- --ignored --test-threads=1 || rc=$$?; \
	  if [ -f "$(ACCEPT_REPORT)" ]; then cat "$(ACCEPT_REPORT)"; else echo "accept: no report at $(ACCEPT_REPORT)"; fi; \
	  exit $$rc

ifeq ($(GROUP),unit)
ZONE_TEST = $(CARGO) test --workspace --lib -- --skip integration::
else
ZONE_TEST = $(MAKE) --no-print-directory test-group GROUP=$(GROUP)
endif
