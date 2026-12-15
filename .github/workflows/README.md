# Hold My Items (Horizon)

Mod nativo, só visual: desenha o seu braço (com a sua skin, largo ou fino) em primeira pessoa,
segurando o item. Posição, inclinação, tamanho e intensidade do movimento ficam em
**Options > Mods > Hold My Items**. Feito sobre o template oficial de mods do Horizon.

## Antes de tudo: atualize o build fixado

O template fixa o Horizon `f1bb66f` (Nightly de 22/11/2026), e nesse build o helper
`local_player_arm_skin` (a skin do braço em primeira pessoa) **ainda não existe**. Ele existe no
código de 14/12/2026. Então, primeiro:

```sh
cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod
cargo horizon-mod update        # move o pin de [native] para o Nightly mais novo
cargo horizon-mod check         # baixa o SDK novo e confere o projeto
```

Se o `check` ou o `build` reclamar de algum nome de função, cole a mensagem na conversa.

## Compilar e jogar

```sh
cargo horizon-mod build
horizon-launcher native-build . --instance "Minha Instância" --trust-native-code
```

Use a versão nativa. O código é só do cliente (`side = "client"`).

## Ajustes

Pose inicial do braço: marcada `TUNE` em `src/lib.rs`, é um palpite. Acerte pelos sliders no
jogo; se o braço aparecer invertido ou torto, o ajuste é nas rotações dessa função.

## Limites conhecidos

- Não foi compilado nem testado no jogo (o ambiente onde foi escrito não tem Rust).
- O Horizon só dá ao mod o pitch da câmera, não velocidade nem rotação lateral. O balanço vem da
  animação de golpe/troca de item mais um leve efeito ao olhar para cima e para baixo; física de
  inércia (lanternas, baldes, slime) não é possível com essa API.
- `capabilities = ["registries"]` é o único valor que o manifesto aceita hoje; o mod não registra
  nada, mas o aviso ao ativar vai citar isso.

## Estrutura

```text
horizon-mod.toml                       # id hold_my_items, side client
Cargo.toml
src/lib.rs                             # hook render_hand + configurações
assets/hold_my_items/lang/             # en_us.json e pt_br.json
```

[MIT](LICENSE)
