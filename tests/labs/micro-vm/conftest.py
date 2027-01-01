"""pytest options of the microVM lab test."""


def pytest_addoption(parser):
    parser.addoption("--keep-failed", action="store_true",
                     help="Leave the lab running for debugging when a case fails")
    parser.addoption("--restart-sherpad", action="store_true",
                     help="Restart sherpad via passwordless sudo to verify microVMs survive a restart")
