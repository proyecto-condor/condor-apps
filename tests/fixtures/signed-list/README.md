# Signed list vector

One list and its signature, for the apps and `condor-backend` to test against ([ADR 0012](../../../docs/adr/0012-signed-list-bytes.md)). The bytes are exact: no line-ending conversion (`.gitattributes`).

| File | What it is |
|---|---|
| `list.txt` | The signed bytes. |
| `list.sig` | The Ed25519 signature of `list.txt`, in hex. |

Key pair: TEST 1 of [RFC 8032 §7.1](https://www.rfc-editor.org/rfc/rfc8032#section-7.1). It is published, so it signs fixtures and never a real list.

```text
seed    9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60
public  d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a
```

| Domain | In the list | Hash |
|---|---|---|
| `bancolombia-seguridad.test` | block | `da0d070ef999ca67` |
| `pagos-banco.test` | block | `9794031845134fdb` |
| `oficial.pagos-banco.test` | except | `21c6f7b83cb58bdb` |
