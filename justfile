# Install locally (release build)
install:
	cargo install --path .
	ln -sf ~/.cargo/bin/koku ~/.cargo/bin/ku

# Install locally (debug build — fast iteration)
dev-install:
	cargo build && cp target/debug/koku ~/.cargo/bin/koku
	ln -sf ~/.cargo/bin/koku ~/.cargo/bin/ku
