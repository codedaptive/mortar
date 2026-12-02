pub(super) fn write_outcome(answer: String) {
    std::fs::write(std::env::var_os("WUJI_TEST_OUTCOME").unwrap(), answer).unwrap();
}
