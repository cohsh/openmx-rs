"""Port2Rust development dependency. See the setup instructions in the README."""

from port2rust_runtime import require

# https://github.com/cohsh/port2rust/tree/e7f317c4a2882263722c77e6be0fa6ed714cc0a2
PIN = "6c17d55ea1dcffc213b5331a60d0164e39eb922f19f96e8e5e9e17e838b8e897"
core = require("0.3.5", PIN, contract=1)
