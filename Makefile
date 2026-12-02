# Mortar workspace targets: test-one, test-group, check, check-cross, test, accept, windows-run, linux-run and script-test. A make
# file named in MAKEFILES may add its own targets beside them.
CARGO ?= cargo
# Every test runs git against throwaway repositories only, so no developer's or machine's git config reaches it
# (a global core.hooksPath or commit.gpgsign would change what the tests see). Set for every target and inherited by
# the git ccvcslib starts, which keeps these two (Wuji step 2: gitio has no per-call environment to set them).
export GIT_CONFIG_GLOBAL := /dev/null
export GIT_CONFIG_NOSYSTEM := 1
# Nor does the identity of whoever runs make: git prefers these variables to the throwaway repository's own config.
unexport GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_AUTHOR_DATE GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL GIT_COMMITTER_DATE
.PHONY: test-one test-group check check-cross test accept windows-run linux-run script-test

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

# The type-check for Linux and Windows from this Mac: for Linux it is the whole proof; for Windows it finds a compile
# error before a run on the Windows machine. Each target's standard library must be installed (rustup target add).
CROSS_TARGETS ?= x86_64-unknown-linux-gnu x86_64-pc-windows-msvc
check-cross:
	@rc=0; for t in $(CROSS_TARGETS); do $(CARGO) check --workspace --all-targets --target $$t || rc=1; done; exit $$rc

# Checks the scripts' own decisions: test_one.sh's path handling (scripts/test_one_tests.sh), and the Windows run's
# suite line, result reading and accept line (scripts/windows_run_tests.sh, on throwaway repositories). Calls no cargo,
# runs no test and reaches no machine.
script-test:
	@rc=0; sh "$(CURDIR)/scripts/test_one_tests.sh" || rc=1; sh "$(CURDIR)/scripts/windows_run_tests.sh" || rc=1; exit $$rc

test:
	@$(MAKE) --no-print-directory test-group GROUP=$(GROUP)

# The acceptance drive, on throwaway repositories: builds every binary of the cli package (mortar and mr), runs
# the cli package's ignored tests in the test target accept (crates/cli/tests/accept) one at a time, and prints the
# report found at $(ACCEPT_REPORT). ACCEPT_AGENT, ACCEPT_MOOT_COPY and ACCEPT_TEAMS pass through from the environment
# for the drive to read; a step whose variable is unset is reported as not run. ACCEPT_TEAMS is the folder of team
# manifests the disk step reads the registered repositories from: no default, and with ACCEPT_MOOT_COPY set and
# ACCEPT_TEAMS unset the disk step fails. Then scripts/accept_run.sh runs the Windows run and then the Linux run at
# HEAD and adds the report's last two lines, `windows: Windows run green at the commit <commit>: PASS` and
# `linux: Linux run green at the commit <commit>: PASS`, each PASS, FAIL or NOT RUN (SPEC-platforms, "make accept").
# Exits with cargo test's status when the drive failed; else 1 when either line is FAIL; else 3 when either is
# NOT RUN; else 0.
ACCEPT_REPORT ?= $(CURDIR)/target/accept/report.txt
accept:
	$(CARGO) build -p cli --bins
	@mkdir -p "$(dir $(ACCEPT_REPORT))"; rm -f "$(ACCEPT_REPORT)"
	@rc=0; ACCEPT_REPORT="$(ACCEPT_REPORT)" $(CARGO) test -p cli --test accept -- --ignored --test-threads=1 || rc=$$?; \
	  if [ -f "$(ACCEPT_REPORT)" ]; then cat "$(ACCEPT_REPORT)"; else echo "accept: no report at $(ACCEPT_REPORT)"; fi; \
	  wrc=0; sh "$(CURDIR)/scripts/accept_run.sh" "$(ACCEPT_REPORT)" windows || wrc=$$?; \
	  lrc=0; sh "$(CURDIR)/scripts/accept_run.sh" "$(ACCEPT_REPORT)" linux || lrc=$$?; \
	  if [ "$$rc" -ne 0 ]; then exit $$rc; fi; \
	  if [ "$$wrc" -eq 1 ] || [ "$$lrc" -eq 1 ]; then exit 1; fi; \
	  if [ "$$wrc" -ne 0 ] || [ "$$lrc" -ne 0 ]; then exit 3; fi; exit 0

# The unit and integration groups on the Windows machine (WINDOWS_HOST, default gammaAI), at COMMIT (default
# develop): scripts/windows_run.sh says how. Output in target/windows-run/<short>/out/.
COMMIT ?= develop
windows-run:
	@sh "$(CURDIR)/scripts/windows_run.sh" "$(COMMIT)"

# The same groups on Linux, in the Windows machine's WSL distro (WSL_DISTRO, default Ubuntu-24.04), at COMMIT:
# scripts/linux_run.sh says how. Output in target/linux-run/<short>/out/.
linux-run:
	@sh "$(CURDIR)/scripts/linux_run.sh" "$(COMMIT)"

ifeq ($(GROUP),unit)
ZONE_TEST = $(CARGO) test --workspace --lib -- --skip integration::
else
ZONE_TEST = $(MAKE) --no-print-directory test-group GROUP=$(GROUP)
endif
