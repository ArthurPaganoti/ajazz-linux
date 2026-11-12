# ajazz-linux

Configurador não oficial para periféricos AJAZZ no Linux: teclados (incluindo os magnéticos / Hall effect), mouses e outros dispositivos. A meta é ter tudo o que o software oficial do Windows oferece: iluminação RGB, efeitos de luz, macros, remapeamento de teclas e ajuste do ponto de acionamento das teclas magnéticas.

> **Status:** desenvolvimento inicial. O projeto ainda não configura nenhum dispositivo. Este README é atualizado a cada funcionalidade nova.

## Índice

1. [Dispositivos](#dispositivos)
2. [Requisitos](#requisitos)
3. [Instalação pelo pacote .deb](#instalação-pelo-pacote-deb)
4. [Compilando a partir do código-fonte](#compilando-a-partir-do-código-fonte)
5. [Permissões de acesso (regra udev)](#permissões-de-acesso-regra-udev)
6. [Identificando o seu dispositivo](#identificando-o-seu-dispositivo)
7. [Solução de problemas](#solução-de-problemas)
8. [Arquitetura](#arquitetura)
9. [Roteiro](#roteiro)
10. [Contribuindo](#contribuindo)
11. [Licença](#licença)

## Dispositivos

| Família de protocolo | Vendor ID | Exemplos | Status |
|---|---|---|---|
| iot_driver (AJAZZ e rebrands) | `3151` | receptor 2.4G `3151:502b`, teclados magnéticos, mouses AJ159 | em pesquisa |
| SONiX AK820 Pro | `0c45` | AK820 Pro | planejado |
| AK820 Max | `1a2c` | AK820 Max Plus | planejado |

Se o seu dispositivo não está na lista, abra uma issue com a saída dos comandos da seção [Identificando o seu dispositivo](#identificando-o-seu-dispositivo).

## Requisitos

- Linux com `systemd` e `udev`. Desenvolvido e testado no Zorin OS 17, que é baseado no Ubuntu 22.04.
- Para compilar:
  - Rust estável, versão 1.85 ou mais nova (edition 2024).
  - `build-essential`, `pkg-config`, `libudev-dev`.

## Instalação pelo pacote .deb

> Ainda não existe pacote publicado. Quando houver, ele vai aparecer na página de Releases do GitHub.

O fluxo vai ser este:

```bash
sudo apt install ./ajazz-linux_<versão>_amd64.deb
```

O pacote vai instalar o programa, a regra udev e o serviço de usuário do systemd. Depois de instalar, desconecte e reconecte o dispositivo.

Para remover:

```bash
sudo apt remove ajazz-linux
```

## Compilando a partir do código-fonte

1. Instale as dependências do sistema:

   ```bash
   sudo apt update
   sudo apt install build-essential pkg-config libudev-dev curl git
   ```

2. Instale o Rust, caso ainda não tenha:

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```

3. Clone o repositório e compile:

   ```bash
   git clone https://github.com/ArthurPaganoti/ajazz-linux.git
   cd ajazz-linux
   cargo build --release
   ```

4. Execute:

   ```bash
   ./target/release/ajazz-linux
   ```

5. Opcional: gere o pacote `.deb` localmente.

   ```bash
   cargo install cargo-deb
   cargo deb
   sudo apt install ./target/debian/ajazz-linux_*.deb
   ```

## Permissões de acesso (regra udev)

O programa fala com o dispositivo pelos arquivos `/dev/hidraw*`. Por padrão, só o root pode abrir esses arquivos. A regra udev libera o acesso para o usuário logado, sem precisar de `sudo`.

1. Copie a regra:

   ```bash
   sudo cp packaging/udev/70-ajazz-linux.rules /etc/udev/rules.d/
   ```

2. Recarregue o udev:

   ```bash
   sudo udevadm control --reload-rules
   sudo udevadm trigger
   ```

3. Desconecte e reconecte o dispositivo, ou o receptor 2.4G.

4. Confira se funcionou. As linhas do dispositivo devem mostrar um `+` no fim das permissões, que indica a ACL do usuário:

   ```bash
   ls -l /dev/hidraw*
   ```

## Identificando o seu dispositivo

1. Liste os dispositivos USB e procure o seu:

   ```bash
   lsusb
   ```

   A linha tem o formato `ID xxxx:yyyy`. O primeiro número é o vendor ID e o segundo é o product ID. Exemplo: `ID 3151:502b 2.4G Wireless Keyboard`.

2. Veja qual `hidraw` pertence a cada interface do dispositivo:

   ```bash
   for device in /sys/class/hidraw/hidraw*; do
     echo "$(basename "$device"): $(grep HID_ID "$device/device/uevent") interface=$(basename "$(readlink -f "$device/device/..")")"
   done
   ```

3. Para abrir uma issue pedindo suporte, anexe também o descritor HID de cada interface. Troque `N` pelo número do hidraw:

   ```bash
   xxd -p /sys/class/hidraw/hidrawN/device/report_descriptor | tr -d '\n'; echo
   ```

## Solução de problemas

| Sintoma | Causa provável | Solução |
|---|---|---|
| Nenhum dispositivo encontrado | Falta a regra udev | Siga a seção [Permissões de acesso](#permissões-de-acesso-regra-udev) |
| `Permission denied` ao abrir `/dev/hidraw*` | Regra udev não aplicada | Rode `sudo udevadm trigger` e reconecte o dispositivo |
| O teclado responde pelo cabo, mas não pelo 2.4G | O receptor repassa os comandos de outro jeito | Abra uma issue com o modelo e o ID do receptor |
| Nada funciona por Bluetooth | O firmware não expõe configuração por Bluetooth | Use o cabo ou o receptor 2.4G |
| Erro de `glibc` ao instalar um `.deb` | Pacote compilado numa distribuição mais nova | Compile a partir do código-fonte |

## Arquitetura

```
crates/protocol   comandos USB de cada família de dispositivos
crates/agent      serviço de usuário do systemd, dono do acesso aos dispositivos
crates/gui        interface gráfica
packaging         regra udev, serviço do systemd e configuração do .deb
```

A interface gráfica nunca abre o dispositivo direto: ela conversa com o agente. Assim, dá pra trocar perfis e aplicar configurações mesmo com a janela fechada.

## Roteiro

- [ ] Documentar o protocolo da família iot_driver (`3151`)
- [ ] Leitura de bateria e versão do firmware
- [ ] Iluminação: cor, efeito, brilho e velocidade
- [ ] RGB por tecla
- [ ] Remapeamento de teclas e camadas
- [ ] Macros
- [ ] Teclas magnéticas: ponto de acionamento, rapid trigger e zona morta
- [ ] Mouses: DPI, taxa de polling e botões
- [ ] Agente como serviço do systemd
- [ ] Interface gráfica
- [ ] Pacote `.deb`

## Contribuindo

1. Faça um fork e crie um branch: `git checkout -b feat/minha-funcionalidade`.
2. Rode `cargo fmt` e `cargo clippy` antes de commitar.
3. Siga o padrão de commits: [Conventional Commits](https://www.conventionalcommits.org/) com [gitmoji](https://gitmoji.dev/) no início.

   | Emoji | Tipo | Uso |
   |---|---|---|
   | ✨ | `feat` | funcionalidade nova |
   | 🐛 | `fix` | correção de bug |
   | 📝 | `docs` | documentação |
   | ♻️ | `refactor` | refatoração sem mudar comportamento |
   | ✅ | `test` | testes |
   | 🔧 | `chore` | configuração e manutenção |
   | 📦 | `build` | empacotamento e dependências |

   Exemplo: `✨ feat(protocol): add battery status query`

4. Use nomes completos e em inglês para variáveis e funções.
5. Abra um pull request descrevendo o que mudou e em qual dispositivo você testou.

## Licença

[MIT](LICENSE)
