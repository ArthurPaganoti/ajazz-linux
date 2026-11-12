# ajazz-linux

Configurador não oficial para periféricos AJAZZ no Linux: teclados (incluindo os magnéticos / Hall effect), mouses e outros dispositivos. A meta é ter tudo o que o software oficial do Windows oferece: iluminação RGB, efeitos de luz, macros, remapeamento de teclas, ajuste do ponto de acionamento das teclas magnéticas e nível de bateria.

> **Status:** desenvolvimento inicial. Hoje o programa, pela linha de comando, detecta os dispositivos suportados, mostra bateria, modelo e firmware, e configura pelo cabo todos os efeitos de luz e as teclas magnéticas do AJAZZ AK680 MAX. Também remapeia teclas. A interface gráfica, as macros, a camada Fn e o modo 2.4G ainda estão em desenvolvimento. Este README é atualizado a cada funcionalidade nova.

## Índice

1. [Dispositivos](#dispositivos)
2. [Requisitos](#requisitos)
3. [Instalação pelo pacote .deb](#instalação-pelo-pacote-deb)
4. [Compilando a partir do código-fonte](#compilando-a-partir-do-código-fonte)
5. [Permissões de acesso (regra udev)](#permissões-de-acesso-regra-udev)
6. [Uso](#uso)
7. [Identificando o seu dispositivo](#identificando-o-seu-dispositivo)
8. [Adicionando um dispositivo novo](#adicionando-um-dispositivo-novo)
9. [Solução de problemas](#solução-de-problemas)
10. [Arquitetura](#arquitetura)
11. [Roteiro](#roteiro)
12. [Contribuindo](#contribuindo)
13. [Licença](#licença)

## Dispositivos

| Dispositivo | ID | Família | Funciona hoje |
|---|---|---|---|
| AJAZZ AK680 MAX (com fio) | `3151:502f` | iot-driver | detecção, modelo e firmware, todos os efeitos de luz, teclas magnéticas (acionamento, soltura, rapid trigger, zona morta), remapeamento de teclas |
| Receptor 2.4G AJAZZ (teclado sem fio) | `3151:502b` | iot-driver | detecção, bateria, estado da conexão |
| AJAZZ AJ159 APEX (2.4G 8K) | `3151:5007` | iot-driver | detecção, bateria (não testado neste projeto) |
| AJAZZ AJ159 APEX (com fio) | `3151:5008` | iot-driver | detecção (não testado neste projeto) |

Famílias planejadas:

| Família | Vendor ID | Exemplos |
|---|---|---|
| iot-driver (AJAZZ e rebrands) | `3151`, `342d`, `347a`, `374a`, `3794` | teclados magnéticos, mouses AJ159 |
| SONiX AK820 Pro | `0c45` | AK820 Pro |
| AK820 Max | `1a2c` | AK820 Max Plus |

Se o seu dispositivo não está na lista, veja [Identificando o seu dispositivo](#identificando-o-seu-dispositivo) e abra uma issue.

## Requisitos

- Linux com `systemd` e `udev`.
- Para usar o pacote `.deb`: `glibc` 2.34 ou mais nova.
- Para compilar:
  - Rust estável, versão 1.85 ou mais nova (edition 2024).
  - `build-essential`.

### Distribuições compatíveis

O programa só depende da `glibc` do sistema, então o mesmo pacote `.deb` funciona em toda distribuição baseada em Ubuntu 22.04 ou mais nova.

| Distribuição | Base | Pacote `.deb` | Compilando do código-fonte |
|---|---|---|---|
| Zorin OS 17 | Ubuntu 22.04 | sim, testado | sim, testado |
| Linux Mint 21.x (Cinnamon, MATE, Xfce) | Ubuntu 22.04 | sim | sim |
| Linux Mint 22.x (Cinnamon, MATE, Xfce) | Ubuntu 24.04 | sim | sim |
| Ubuntu 22.04, 24.04 e mais novos | — | sim | sim |
| Pop!_OS 22.04 e 24.04 | Ubuntu | sim | sim |
| elementary OS 7 e 8 | Ubuntu | sim | sim |
| Debian 12 e mais novos | — | sim | sim |
| LMDE 6 | Debian 12 | sim | sim |
| Fedora, Arch, openSUSE | — | não (pacote próprio planejado) | sim |

O pacote é sempre compilado no Ubuntu 22.04, a base suportada mais antiga, pra funcionar também nas distribuições mais novas. Para conferir a versão da `glibc` do seu sistema:

```bash
ldd --version | head -1
```

## Instalação pelo pacote .deb

> Ainda não existe pacote publicado nos Releases do GitHub. Por enquanto, gere o pacote localmente seguindo o passo 5 de [Compilando a partir do código-fonte](#compilando-a-partir-do-código-fonte).

1. Instale o pacote:

   ```bash
   sudo apt install ./ajazz-linux_0.1.0-1_amd64.deb
   ```

   O pacote instala:

   | Arquivo | Função |
   |---|---|
   | `/usr/bin/ajazz-linux` | o programa |
   | `/usr/lib/udev/rules.d/70-ajazz-linux.rules` | libera o acesso aos dispositivos sem `sudo` |
   | `/usr/share/doc/ajazz-linux/README.md` | este tutorial |

   Na instalação, o pacote recarrega as regras do udev automaticamente.

2. Desconecte e reconecte o dispositivo, ou o receptor 2.4G.

3. Teste:

   ```bash
   ajazz-linux list
   ```

Para remover:

```bash
sudo apt remove ajazz-linux
```

## Compilando a partir do código-fonte

1. Instale as dependências do sistema:

   ```bash
   sudo apt update
   sudo apt install build-essential curl git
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

4. Instale a regra udev, seguindo a seção [Permissões de acesso](#permissões-de-acesso-regra-udev), e execute:

   ```bash
   ./target/release/ajazz-linux list
   ```

5. Opcional: gere e instale o pacote `.deb`:

   ```bash
   cargo install cargo-deb
   cargo deb -p ajazz-cli
   sudo apt install ./target/debian/ajazz-linux_0.1.0-1_amd64.deb
   ```

6. Opcional: rode os testes:

   ```bash
   cargo test
   ```

## Permissões de acesso (regra udev)

O programa fala com o dispositivo pelos arquivos `/dev/hidraw*`. Por padrão, só o root pode abrir esses arquivos. A regra udev libera o acesso para o usuário logado, sem precisar de `sudo`. Quem instalou pelo `.deb` pode pular esta seção.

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

## Uso

### Listar os dispositivos suportados conectados

```bash
ajazz-linux list
```

```
3151:502b  receiver  iot-driver  AJAZZ 2.4G Receiver  (/dev/hidraw8)
```

As colunas são: ID do dispositivo, tipo, família de protocolo, nome e o arquivo `hidraw` usado pra configuração.

### Ver bateria e conexão

```bash
ajazz-linux status
```

```
AJAZZ AK680 MAX: battery unknown, charging
AJAZZ 2.4G Receiver: battery 97%, link connected
```

- `battery`: carga em porcentagem. Aparece `unknown` quando o dispositivo está dormindo ou ainda não respondeu.
- `link`: `connected` quando o receptor está falando com o teclado ou mouse, `not ready` quando o dispositivo está desligado, dormindo ou fora de alcance. Pressione uma tecla ou mexa o mouse e rode de novo.

Pelo cabo, a bateria aparece como `unknown`, porque o teclado só informa a carga no modo sem fio. O estado de carga (`charging`, `fully charged`, `not charging`) aparece mesmo assim.

### Ver modelo e firmware

```bash
ajazz-linux info
```

```
AJAZZ AK680 MAX: model 2336, firmware 0x0317
```

Funciona com o teclado conectado pelo cabo.

### Iluminação

Os comandos de luz funcionam com o teclado conectado pelo cabo. A configuração fica gravada no teclado, então continua valendo depois no 2.4G ou no Bluetooth.

Ver a configuração atual:

```bash
ajazz-linux lighting show
```

```
AJAZZ AK680 MAX: effect wave, brightness 4, speed 3, direction left, color 00ff00
```

Listar os efeitos disponíveis, o que cada um aceita e as direções:

```bash
ajazz-linux lighting effects
```

Mudar a luz. Só os valores informados mudam; o resto continua como está:

```bash
ajazz-linux lighting set --effect always-on --color ff0000
ajazz-linux lighting set --effect wave --direction left --speed 3
ajazz-linux lighting set --effect breath --rainbow
ajazz-linux lighting set --brightness 2
ajazz-linux lighting set --effect off
```

| Opção | Valores |
|---|---|
| `--effect` | nome do efeito, como `always-on`, `breath`, `wave`, `ripple`, `snake`, `meteor`, `off` (lista completa em `lighting effects`) |
| `--brightness` | de `0` a `4` |
| `--speed` | de `0` (mais lento) a `4` (mais rápido) |
| `--direction` | depende do efeito: `right`, `left`, `up`, `down`, `zigzag`, `return`, `outward`, `inward`, `clockwise`, `anticlockwise`, `upright`, `separate`, `intersect` |
| `--color` | cor única em hexadecimal, como `ff0000` (vermelho), `00ff00` (verde), `0000ff` (azul) |
| `--rainbow` | usa as cores do arco-íris no lugar de uma cor única |
| `--picture-slot` | de `1` a `10`, imagem personalizada usada pelo efeito `user-picture` |

### Teclas magnéticas

Também funciona com o teclado conectado pelo cabo, e a configuração fica gravada no teclado.

Ver a configuração de todas as teclas, ou só de algumas:

```bash
ajazz-linux magnetism show
ajazz-linux magnetism show --keys a,w,s,d
```

```
AJAZZ AK680 MAX
key            actuation  release rapid-trigger rt-press rt-release dead-zone  mode
a                   2.00     2.80           off     0.50       0.50      0.30  normal
```

Todas as distâncias são em milímetros.

| Coluna | Significado |
|---|---|
| `actuation` | profundidade em que a tecla é acionada |
| `release` | profundidade em que a tecla é solta |
| `rapid-trigger` | `on` quando o rapid trigger está ligado |
| `rt-press` | quanto a tecla precisa descer pra acionar de novo com o rapid trigger |
| `rt-release` | quanto a tecla precisa subir pra soltar com o rapid trigger |
| `dead-zone` | zona morta no topo do curso |
| `mode` | modo da tecla: `normal`, `dynamic-keystroke`, `mod-tap`, `toggle-hold`, `toggle-dots`, `gamepad-key` ou `snap-tap` |

Mudar a configuração. Sem `--keys`, a mudança vale pra todas as teclas:

```bash
ajazz-linux magnetism set --keys w,a,s,d --actuation 1.2 --rapid-trigger on --rapid-trigger-press 0.3 --rapid-trigger-release 0.3
ajazz-linux magnetism set --actuation 2.0 --release 2.8
ajazz-linux magnetism set --dead-zone 0.2
ajazz-linux magnetism set --keys w,a,s,d --rapid-trigger off
```

| Opção | Valores |
|---|---|
| `--keys` | nomes separados por vírgula: letras, números, `escape`, `tab`, `caps-lock`, `left-shift`, `left-control`, `left-alt`, `left-meta`, `space`, `enter`, `backspace`, `up`, `down`, `left`, `right`, `fn` e outros |
| `--actuation`, `--release` | de `0.10` a `3.40` |
| `--rapid-trigger` | `on` ou `off` |
| `--rapid-trigger-press`, `--rapid-trigger-release` | de `0.01` a `2.00` |
| `--dead-zone` | de `0.00` a `1.00` |

Os valores padrão de fábrica do AK680 MAX são: acionamento 2.00, soltura 2.80, rapid trigger desligado com sensibilidade 0.50 e zona morta 0.30.

### Remapeamento de teclas

Funciona com o teclado conectado pelo cabo. A configuração fica gravada no perfil ativo do teclado.

Ver o que cada tecla faz na camada principal e na camada Fn:

```bash
ajazz-linux keys show
ajazz-linux keys show --function-layer
```

Fazer uma tecla enviar outra, desativar uma tecla ou restaurar a função de fábrica:

```bash
ajazz-linux keys set caps-lock escape
ajazz-linux keys disable left-meta
ajazz-linux keys reset caps-lock left-meta
ajazz-linux keys reset
```

Sem nomes de tecla, `keys reset` restaura o teclado inteiro. Os nomes aceitos são os mesmos da seção [Teclas magnéticas](#teclas-magnéticas), além de `f1` a `f12`, `insert`, `home`, `end`, `page-up`, `page-down`, `print-screen`, `pause`, `menu` e as teclas do teclado numérico (`keypad-1`, `keypad-plus`...).

Na camada Fn, funções especiais como troca de canal Bluetooth/2.4G, controle de mídia e ajuste de luz aparecem como `special:xxxxxxxx`. Elas ainda não podem ser alteradas pelo programa.

### Listar todas as interfaces HID

```bash
ajazz-linux interfaces
```

```
/dev/hidraw5   3151:502b  interface 0  usage 0001:0006  2.4G Wireless Keyboard
/dev/hidraw6   3151:502b  interface 1  usage 000c:0001  2.4G Wireless Keyboard
/dev/hidraw8   3151:502b  interface 2  usage ffff:0002  2.4G Wireless Keyboard
```

Mostra todos os dispositivos HID do computador, inclusive os não suportados. Use a saída desse comando pra pedir suporte a um dispositivo novo.

### Ajuda

```bash
ajazz-linux --help
ajazz-linux --version
```

## Identificando o seu dispositivo

1. Liste os dispositivos USB e procure o seu:

   ```bash
   lsusb
   ```

   A linha tem o formato `ID xxxx:yyyy`. O primeiro número é o vendor ID e o segundo é o product ID. Exemplo: `ID 3151:502b 2.4G Wireless Keyboard`.

2. Veja as interfaces HID do dispositivo:

   ```bash
   ajazz-linux interfaces
   ```

   Normalmente, a interface de configuração é a que tem `usage` começando com `ff` (página de uso do fabricante), como `ffff:0002`.

3. Pra abrir uma issue pedindo suporte, anexe a saída dos dois comandos acima, o modelo exato (etiqueta embaixo do dispositivo) e o descritor HID da interface de configuração. Troque `N` pelo número do hidraw:

   ```bash
   xxd -p /sys/class/hidraw/hidrawN/device/report_descriptor | tr -d '\n'; echo
   ```

## Adicionando um dispositivo novo

Os dispositivos ficam no arquivo `crates/protocol/data/devices.toml`. Se o seu dispositivo usa uma família que já existe, basta adicionar uma entrada:

```toml
[[device]]
name = "AJAZZ Example Keyboard"
vendor_id = 0x3151
product_id = 0x1234
kind = "keyboard"
family = "iot-driver"
control_usage_page = 0xffff
control_usage = 0x02
```

| Campo | Valores |
|---|---|
| `kind` | `keyboard`, `mouse` ou `receiver` |
| `family` | `iot-driver` |
| `control_usage_page` e `control_usage` | os dois números da coluna `usage` em `ajazz-linux interfaces`, da interface de configuração |

Depois, recompile com `cargo build --release`, rode `cargo test` e confira com `ajazz-linux list`.

## Solução de problemas

| Sintoma | Causa provável | Solução |
|---|---|---|
| `No supported device found` | Dispositivo fora do banco de dispositivos | Veja [Adicionando um dispositivo novo](#adicionando-um-dispositivo-novo) |
| `failed to access /dev/hidrawN: Permission denied` | Falta a regra udev | Siga a seção [Permissões de acesso](#permissões-de-acesso-regra-udev) |
| `battery unknown, link not ready` | Teclado ou mouse dormindo, desligado ou longe | Pressione uma tecla e rode de novo |
| O dispositivo responde pelo cabo, mas não pelo 2.4G | O receptor repassa os comandos de outro jeito | Abra uma issue com o modelo e o ID do receptor |
| Nada funciona por Bluetooth | O firmware não expõe configuração por Bluetooth | Use o cabo ou o receptor 2.4G |
| Erro de `glibc` ao instalar o `.deb` | Distribuição mais antiga que o Ubuntu 22.04 | Compile a partir do código-fonte |

## Arquitetura

```
crates/protocol           biblioteca: acesso ao hidraw, detecção e protocolos
  data/devices.toml       banco de dispositivos suportados
  src/hidraw.rs           envio e leitura de feature reports
  src/discovery.rs        enumeração das interfaces HID pelo sysfs
  src/report_descriptor.rs  identificação da interface de configuração
  src/detection.rs        cruza as interfaces com o banco de dispositivos
  src/families/           um módulo por família de protocolo
    iot_driver/mod.rs     transporte, checksum, informações e bateria
    iot_driver/lighting.rs  efeitos de luz, direções e cores
    iot_driver/magnetism.rs  teclas magnéticas por tecla
    iot_driver/keymap.rs  leitura e gravação do mapa de teclas
  src/key_matrix.rs       posição de cada tecla na matriz do teclado
  src/keycodes.rs         nomes das teclas pelos códigos HID
  data/matrices/          matriz de teclas de cada modelo
crates/cli                programa de linha de comando ajazz-linux
packaging/udev            regra udev
packaging/debian          scripts de instalação do .deb
```

Próximas peças:

- `crates/agent`: serviço de usuário do systemd, dono do acesso aos dispositivos.
- `crates/gui`: interface gráfica que conversa com o agente.

## Roteiro

- [x] Detecção automática dos dispositivos suportados
- [x] Leitura de bateria e estado da conexão (linha de comando)
- [x] Pacote `.deb` com regra udev
- [ ] Documentar o protocolo completo da família iot-driver (`3151`)
- [x] Modelo e versão do firmware
- [x] Iluminação pelo cabo: todos os efeitos, cor, arco-íris, brilho, velocidade e direção
- [ ] Iluminação e configuração pelo receptor 2.4G
- [ ] RGB por tecla
- [x] Remapeamento de teclas da camada principal pelo cabo
- [ ] Edição da camada Fn e funções especiais (mídia, canais, luz)
- [ ] Macros
- [x] Teclas magnéticas pelo cabo: acionamento, soltura, rapid trigger e zona morta por tecla
- [ ] Modos avançados por tecla: DKS, mod-tap, toggle e Snap Tap
- [ ] Mouses: DPI, taxa de polling e botões
- [ ] Agente como serviço do systemd
- [ ] Interface gráfica com a porcentagem de bateria de cada dispositivo sem fio
- [ ] Aviso de bateria fraca
- [ ] Build automático do `.deb` no GitHub Actions em Ubuntu 22.04, publicado nos Releases
- [ ] Pacotes para Fedora (`.rpm`) e Arch (AUR)

## Contribuindo

1. Faça um fork e crie um branch: `git checkout -b feat/minha-funcionalidade`.
2. Rode `cargo fmt`, `cargo clippy --all-targets -- -D warnings` e `cargo test` antes de commitar.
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

4. Use nomes completos e em inglês para variáveis e funções, sem abreviações.
5. Não coloque comentários nem docstrings no código: nomes claros fazem esse papel.
6. Abra um pull request descrevendo o que mudou e em qual dispositivo você testou.

## Licença

[MIT](LICENSE)
