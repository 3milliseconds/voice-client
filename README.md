# Voice Client

A local-only mock SIP client for macOS that initiates SIP calls using mTLS over TCP 5061 and carries media using SRTP (SDES).

## Features

- SIP over TLS (SIPS) using TCP 5061
- mTLS authentication
- SRTP media encryption with SDES keying
- G.711u (PCMU) and G.711a (PCMA) codecs
- DTMF out-of-band (RFC2833)
- Audio device management
- Configurable via TOML

## Building

```bash
cargo build --release
```

If `libpjproject` is not available, the `ffi` crate falls back to a built-in mock backend.

### Build With Local PJSIP (No System Install)

You can download and build PJSIP into the repository without installing it globally.

```bash
# from repo root
mkdir -p .vendor
git clone --depth 1 https://github.com/pjsip/pjproject.git .vendor/pjproject

cd .vendor/pjproject
./configure --prefix="$PWD/local" CFLAGS="-fPIC" CXXFLAGS="-fPIC"
make dep
make -j"$(sysctl -n hw.ncpu)"
make install
```

Then build this workspace against that local copy:

```bash
cd /path/to/voice-client
PJSIP_PKGCONFIG="$PWD/.vendor/pjproject/local/lib/pkgconfig/libpjproject.pc" \
cargo build --release
```

You can also use:

```bash
PKG_CONFIG_PATH="$PWD/.vendor/pjproject/local/lib/pkgconfig" cargo build --release
```

When local PJSIP is detected, build output will include:
- `using libpjproject from .../libpjproject.pc`

## Configuration

Copy `config.toml.example` to `config.toml` and edit with your settings:

```bash
cp config.toml.example config.toml
```

### Required Fields

- `sip.server_ip`: SIP server IP address
- `sip.server_port`: SIP server port (default: 5061)
- `sip.from_number`: Your E.164 number (e.g., +15512041686)
- `sip.transport`: "tls" or "udp"
- `sip.use_mtls`: true for mTLS authentication
- `media.codecs`: ["pcmu", "pcma"]
- `media.ptime_ms`: 20
- `media.srtp_mode`: "mandatory" or "disabled"
- `media.dtmf_payload_type`: 101
- `audio.input_device`: Input device ID
- `audio.output_device`: Output device ID

### TLS Fields (required when using mTLS)

- `tls.ca_path`: Path to CA certificate
- `tls.client_cert_path`: Path to client certificate
- `tls.client_key_path`: Path to client private key

## Usage

### Check status
```bash
voice-client status
```

### Make a call
```bash
voice-client call +18482676500
```

### Hang up
```bash
voice-client hangup
```

### Mute/Unmute
```bash
voice-client mute on
voice-client mute off
```

### List audio devices
```bash
voice-client devices
```

### Set audio devices
```bash
voice-client set-input <device-id>
voice-client set-output <device-id>
```

## Architecture

The project is organized as a Cargo workspace with three crates:

- `ffi`: Low-level FFI bindings to PJSIP C API
- `core`: Safe Rust wrappers and business logic
- `client`: CLI application

## Security

- TLS 1.2 only
- Public CA-signed certificates (DigiCert)
- SRTP mandatory for media
- mTLS for signaling
- No plaintext secrets in logs

## Development

### Running tests

```bash
cargo test
```

### License

MIT
