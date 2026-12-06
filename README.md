# Talune Protocol

> Crate consumida pelo [talune-app](https://github.com/Velora-Audio/talune-app) e pelas crates do core, fixada por tag.

Contrato versionado entre o core, o áudio e o app Talune. Sem regra de negócio,
áudio ou UI.

## Conteúdo

| Caminho | Papel |
| --- | --- |
| `src/` | tipos Rust do envelope, métodos, eventos e erros |
| `schema/v1/` | JSON Schema para clientes fora de Rust |
| `fixtures/` | mensagens de conformidade |
| `docs/` | semântica, versionamento e transportes |

## Modelo

Cada mensagem é uma linha JSON UTF-8:

```json
{"type":"request","id":7,"method":"search","params":{"query":"bob dylan","limit":5}}
```

- `hello`: handshake e capabilities.
- `request`: comando com `id` crescente.
- `response`: resultado ou erro, nunca os dois.
- `event`: notificação do servidor.

## Compatibilidade

- Mesmo `major` é compatível.
- `minor` só adiciona campo opcional, método ou capability.
- Campo desconhecido é ignorado.
- Valores extensíveis usam string, não enum fechado.

A versão da wire está em `src/lib.rs`; as mudanças estão no
[CHANGELOG.md](CHANGELOG.md).

## Build

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Documentação

[docs/README.md](docs/README.md) e [docs/versioning.md](docs/versioning.md).

## Licença

FSL-1.1-ALv2 (source-available; cada versão vira Apache 2.0 dois anos após publicada). Ver [LICENSE](LICENSE).
