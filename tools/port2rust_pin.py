"""Port2Rust development dependency. See the setup instructions in the README."""

from port2rust_runtime import require

# https://github.com/cohsh/port2rust/tree/316d8a96e5660cfdcdd318785407ed4bfa09ec71
PIN = "ac308fd778954f106f14614f35ebbaebeddae5a51cd607cbcf942d15f0236f94"
core = require("0.3.7", PIN, contract=1)
