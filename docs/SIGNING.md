# Release signing / Release 簽章驗證

Creator: HHHuang. License: MIT.

Release assets include the binary, `SHA256SUMS`, and a cosign signature
bundle (`*.bundle`) made with a local cosign key pair. The public key is
published as `cosign.pub` in this repository; the private key never leaves
the maintainer's machine and is never committed.

Verify / 驗證方式:

```bash
sha256sum -c SHA256SUMS
cosign verify-blob \
  --key cosign.pub \
  --bundle taiwan-procurement-radar-v1.0.0-linux-x86_64.bundle \
  taiwan-procurement-radar-v1.0.0-linux-x86_64
```

A failed verification means: do not run the binary; re-download from the
official GitHub Release and check again. 驗證失敗請勿執行，重新自官方
Release 下載後再驗。
