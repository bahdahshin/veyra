FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends llvm-19 gcc libc6-dev binutils strace && rm -rf /var/lib/apt/lists/*
COPY veyra *.vy audit /work/
WORKDIR /work
ENTRYPOINT ["bash","audit"]
