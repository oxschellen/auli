import { createSystem, defaultConfig, defineConfig } from "@chakra-ui/react";

// Single source of truth for color. Primitives are the raw palette (the brand's
// ink and violet, D-COR-2); semantic tokens are what components consume, and carry both a
// light (`_light`) and `_dark` value so color mode is a data change, not a code
// change. Never `base`: Chakra's own theme declares `_light` for `fg`, `border`,
// `bg.subtle`…, the merge keeps both keys, and `_light` wins (D-COR-1). See
// THEME.md for the token vocabulary and the literal→token mapping.
const config = defineConfig({
  theme: {
    tokens: {
      colors: {
        // ── primitives: mode-agnostic raw palette ──
        brand: {
          50: { value: "#e9e3fd" },
          400: { value: "#b7a1ff" }, // ação sobre fundo escuro
          500: { value: "#6d3bef" }, // o violeta do logotipo
          700: { value: "#5527c9" }, // hover e texto pequeno
        },
        ink: { value: "#1b1a2e" },
        canvas: { value: "#ffffff" },
        parchment: { value: "#f6f6f9" },
        // neutral scale consolidating the 10+ ad-hoc grays
        neutral: {
          100: { value: "#eeedf4" },
          200: { value: "#e5e4ec" }, // was also e0e0e0 / e9ecef / ced4da
          400: { value: "#9d9bad" },
          500: { value: "#5d5b72" }, // was also 4a5568 / 6c757d / 7a7a7a
          700: { value: "#3a3850" }, // was also 2d3748 / 475569
        },
        // Chat: the user's message bubble (system/bot replies are plain bg.canvas)
        bubble: { value: "#e9e3fd" },
      },
      // One body font for the whole app — tabs, chat bubbles, inputs, lists.
      // Components reference fontFamily="body" instead of repeating this stack.
      fonts: {
        body: {
          value:
            '"SF Pro Text", system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
        },
      },
    },
    semanticTokens: {
      colors: {
        // ── semantic: what components reference; { light, dark } ──
        bg: {
          // Ninguém aqui escreve `bg="bg"`, mas as receitas do Chakra escrevem (a linha da tabela, o
          // rádio). Sem este valor elas ficam no preto puro do Chakra, fora da paleta.
          DEFAULT: { value: { _light: "{colors.canvas}", _dark: "#1b1a28" } },
          canvas: { value: { _light: "{colors.canvas}", _dark: "#1b1a28" } },
          // Quase-preto no escuro (era #000000): com o preto puro as superfícies (`canvas`)
          // flutuavam sem degrau, e o contraste máximo cansava na leitura longa (D-UI-4).
          app: { value: { _light: "{colors.parchment}", _dark: "#131220" } },
          // O bloco do Resumo da resposta do chat (D-UI-6): um tom do violeta da marca, nos dois modos.
          resumo: { value: { _light: "#f4f1fe", _dark: "#28234a" } },
          subtle: { value: { _light: "{colors.neutral.100}", _dark: "#262539" } },
          inverted: { value: { _light: "#000000", _dark: "#000000" } }, // header stays black both modes
          // translucent hover overlay that reads correctly on any surface
          overlay: { value: { _light: "rgba(0,0,0,0.06)", _dark: "rgba(255,255,255,0.1)" } },
          // fill for inert/unavailable states on the Brazil selection map
          mapInactive: { value: { _light: "{colors.neutral.200}", _dark: "#2f2e42" } },
          // Estado SELECIONÁVEL do mapa: um violeta mais leve que o `accent`, porque cobre área
          // grande, mas a 3:1 da superfície (WCAG 1.4.11), porque o mapa não tem outro rótulo. O
          // que separa os estados é o traço (`bg.canvas`), que acompanha o modo.
          mapActive: { value: { _light: "#9b7bf4", _dark: "#7257d6" } },
          // Realce de hover/foco no mapa: escurece no claro e clareia no escuro, longe do
          // selecionável e sem parentesco com o cinza inerte.
          mapActiveHover: { value: { _light: "{colors.brand.700}", _dark: "{colors.brand.400}" } },
          // search-term highlight (<mark>). Translucent like `overlay` so it reads on any surface
          // it lands on (canvas, app, subtle) without a per-surface variant. Amber on purpose:
          // `accent` is the link color here, and marking matches in it would read as clickable.
          highlight: { value: { _light: "rgba(250,204,21,0.45)", _dark: "rgba(250,204,21,0.28)" } },
          // Pista de rolagem da lista de seções (sidebar/drawer): a sombra na borda que diz "há mais
          // itens além daqui". Escura no claro e clara no escuro — sombra preta some sobre o
          // `bg.app` escuro.
          scrollCue: { value: { _light: "rgba(15,23,42,0.18)", _dark: "rgba(255,255,255,0.16)" } },
          // Item ATIVO da lista de seções, com texto em `accent.strong` (≥ 4,5:1 nos dois modos;
          // conferido em `system.test.ts`).
          navActive: { value: { _light: "{colors.brand.50}", _dark: "#2c2750" } },
        },
        fg: {
          DEFAULT: { value: { _light: "{colors.ink}", _dark: "#f1f0f7" } },
          muted: { value: { _light: "{colors.neutral.500}", _dark: "#aba9c0" } },
          // Text on inverted (always-black) surfaces, e.g. the header. Kept as
          // flat 2-level leaves on purpose: Chakra v3 does not reliably emit a
          // 3-level semantic var (fg.inverted.muted) when the parent carries a
          // DEFAULT, which left the header subtitle with no resolved color — it
          // fell back to `fg`, invisible on the black header in light mode.
          inverted: { value: { _light: "#ffffff", _dark: "#ffffff" } },
          invertedMuted: {
            value: { _light: "rgba(255,255,255,0.6)", _dark: "rgba(255,255,255,0.6)" },
          },
          // text inside a <mark>: the browser default forces near-black, unreadable over a dark
          // surface. Flat 2-level leaf for the same reason as `inverted` above.
          highlight: { value: { _light: "{colors.ink}", _dark: "#ffffff" } },
          // Rótulo de controle INERTE (aba de coleção que a entidade não tem). Precisa ser um
          // degrau visível abaixo de `muted`, que já é a cor da aba não-selecionada mas clicável —
          // sem isso, "inativa" e "apenas não-escolhida" ficam indistinguíveis. Contraste baixo de
          // propósito (~2,5:1 sobre `bg.subtle`): a WCAG 1.4.3 dispensa componentes inativos, e a
          // dica de que o botão não responde é justamente o apagamento. Irmão de `bg.mapInactive`.
          disabled: { value: { _light: "{colors.neutral.400}", _dark: "#6b6982" } },
          // Sigla da UF desenhada sobre o realce do mapa (`bg.mapActiveHover`): a mesma dupla do
          // `accent.fg` sobre o `accent`. Folha plana de 2 níveis pelo mesmo motivo de `inverted`.
          mapLabel: { value: { _light: "#ffffff", _dark: "{colors.ink}" } },
          // O violeta do logotipo (o "A" e o pingo do "i"). Não é o `accent`: no escuro a marca tem
          // o seu próprio tom, definido em ícones/files/auli-icone-tinta-violeta/LEIAME.md.
          marca: { value: { _light: "{colors.brand.500}", _dark: "#8b63f5" } },
        },
        border: {
          DEFAULT: { value: { _light: "{colors.neutral.200}", _dark: "#302f44" } },
          // hairline on inverted (always-black) surfaces, e.g. header
          inverted: {
            value: { _light: "rgba(255,255,255,0.12)", _dark: "rgba(255,255,255,0.12)" },
          },
        },
        accent: {
          DEFAULT: { value: { _light: "{colors.brand.500}", _dark: "{colors.brand.400}" } },
          // Texto sobre preenchimento `accent`. No escuro o violeta de ação é claro, para ler como
          // link sobre a superfície; por isso o texto dentro dele é a tinta, e não o branco.
          fg: { value: { _light: "#ffffff", _dark: "{colors.ink}" } },
          // Um degrau além do `accent`: texto pequeno sobre `bg.resumo` e `bg.navActive`, e o hover
          // de botões e links.
          strong: { value: { _light: "{colors.brand.700}", _dark: "#cbbcff" } },
        },
        bubble: {
          user: { value: { _light: "{colors.bubble}", _dark: "#332c5c" } },
        },
        // Selo "depende de condição" das fontes (D-UI-8).
        condicional: {
          bg: { value: { _light: "#fff3e0", _dark: "#3a2a12" } },
          fg: { value: { _light: "#8a4600", _dark: "#ffcc80" } },
        },
      },
      shadows: {
        // A caixa de mensagem descolada do fundo (D-UI-4) e o painel que abre sobre ela.
        composer: {
          value: { _light: "0 2px 10px rgba(15,23,42,0.06)", _dark: "0 2px 10px rgba(0,0,0,0.35)" },
        },
        popover: {
          value: {
            _light: "0 10px 30px rgba(15,23,42,0.16)",
            _dark: "0 10px 30px rgba(0,0,0,0.5)",
          },
        },
        // accent-colored focus ring for text inputs
        focusRing: {
          value: {
            _light: "0 0 0 3px rgba(109,59,239,0.15)",
            _dark: "0 0 0 3px rgba(183,161,255,0.25)",
          },
        },
        // subtle lift used by hoverable cards (e.g. the state-selection cards)
        cardHover: {
          value: {
            _light: "0 4px 16px rgba(0,0,0,0.08)",
            _dark: "0 4px 16px rgba(0,0,0,0.4)",
          },
        },
      },
    },
  },
});

export const system = createSystem(defaultConfig, config);
