# Estudo-tema-marca — o tema claro corrigido e as cores da marca

**Data:** 28/12/2026 · **Status:** proposto; código testado numa cópia da `main`, ainda não aplicado.
**Base:** `main` em `65057e5` (28/12/2026), frontend v0.1.92.
**Leitura prévia:** `auli-frontend/THEME.md`, `src/theme/system.js`, `src/app/AppHeader.tsx` e
`ícones/files/auli-icone-tinta-violeta/LEIAME.md`.

> Documento único para o Claude Code: o estudo e o passo a passo. Trabalhe **um passo de cada vez** e
> confirme comigo (Carlos) nos portões marcados (§8). Branch nova a partir da `main`. Nada de push,
> merge ou deploy sem confirmação.
> O código daqui **foi compilado e testado** contra a base acima. Se a `main` tiver andado, o
> repositório vence: refaça o encaixe, não force o patch.

---

## 1. O pedido e a resposta curta

Duas coisas, nesta ordem:

1. **Corrigir o tema claro.** Sete tokens de cor do `system.js` são ignorados no modo claro. A tela
   mostra os cinzas padrão do Chakra, e não os do `THEME.md`.
2. **Usar a cor da marca.** O ícone é tinta e violeta desde outubro, mas o app ainda usa o azul e os
   cinzas da análise de design da Apple, e escreve "Auli" em texto comum no cabeçalho.

As duas cabem em **um PR com dois commits**. São 13 arquivos em `src/` (dois deles novos: o teste do
tema e o componente do logotipo) e quatro documentos. Servidor, packs, dados e contrato da API não
mudam. Tipografia, listas, ícones e o desenho da resposta também não.

**Não publique só o primeiro commit.** Ele faz valer o cinza `#64748b`, que fica abaixo do contraste
mínimo (§2). O segundo commit traz o cinza certo.

## 2. O defeito do tema claro

O `system.js` escreve o valor claro de cada token como `base`. O tema padrão do Chakra (3.38.0)
escreve o dele como `_light`. O `createSystem` junta os dois objetos, as duas chaves sobrevivem, e no
modo claro o `_light` vence. Não há erro nem aviso.

Só são atingidos os tokens cujo nome o Chakra também usa. Medido no `system.tokens`:

| Token | O `THEME.md` prevê | A tela mostra |
| --- | --- | --- |
| `fg` | `#1d1d1f` | `#09090b` |
| `fg.muted` | `#64748b` | `#52525b` |
| `fg.inverted` | `#ffffff` | `#fafafa` |
| `bg.subtle` | `#f1f5f9` | `#fafafa` |
| `bg.inverted` | `#000000` | `#09090b` |
| `border` | `#e2e8f0` | `#e4e4e7` |
| `border.inverted` | `rgba(255,255,255,.12)` | `#27272a` |

O modo escuro não tem o problema, porque os dois lados usam `_dark`.

**A correção revela outro defeito.** Com `_light`, o `fg.muted` passa a ser mesmo `#64748b`, e o
contraste cai para 4,37:1 sobre `bg.app`, 4,34 sobre `bg.subtle` e 4,43 sobre `bg.resumo`. O mínimo
para texto é 4,5 (WCAG 1.4.3). Por isso os dois commits vão juntos.

**No escuro, hoje,** o branco sobre o azul `#2997ff` dos botões dá 3,02:1. A troca de paleta resolve.

## 3. Decisões

| | O quê | Por quê |
| --- | --- | --- |
| **D-COR-1** | O valor claro de todo token semântico é `_light`, nunca `base` | É a chave do Chakra; com a mesma chave, o nosso valor substitui o dele. A alternativa, apagar o `_light` do tema padrão, exigiria mexer em tokens que não são nossos |
| **D-COR-2** | A paleta é a da marca: tinta `#1b1a2e`, violeta `#6d3bef` e cinzas da família da tinta | Uma cor de ação só, a mesma do ícone. Âmbar (busca), laranja (depende de condição) e vermelho (erro) ficam: são sinais, não marca |
| **D-COR-3** | No escuro, o `accent` é o violeta claro `#b7a1ff`, com texto em tinta por cima | Como link, precisa ser claro para ler sobre o fundo escuro. Com o `accent.fg` em tinta, a dupla `accent` + `accent.fg` continua certa em todos os botões, sem mexer neles. A alternativa, um token só para preenchimento, tocaria nove lugares e deixaria uma armadilha: branco sobre `accent` no escuro daria 2,2:1 |
| **D-COR-4** | Hover de botão e de link é `accent.strong` | Hoje é `brand.600`, um primitivo sem valor escuro, o que o próprio `THEME.md` proíbe em componente |
| **D-COR-5** | O logotipo é um componente, `Marca`, com o token `fg.marca` | O `LEIAME.md` do ícone define um violeta próprio para fundo escuro, `#8b63f5`, diferente do `accent`. Embutido, e não `<img>`, porque o app troca de modo sem recarregar |
| **D-COR-6** | O teste do tema confere o contraste de cada par em uso, nos dois modos | A próxima troca de cor falha no teste, e não na tela |

## 4. A paleta

| Token | Claro | Escuro |
| --- | --- | --- |
| `bg.app` | `#f6f6f9` | `#131220` |
| `bg.canvas` e `bg` | `#ffffff` | `#1b1a28` |
| `bg.subtle` | `#eeedf4` | `#262539` |
| `bg.resumo` | `#f4f1fe` | `#28234a` |
| `bg.navActive` | `#e9e3fd` | `#2c2750` |
| `bubble.user` | `#e9e3fd` | `#332c5c` |
| `fg` | `#1b1a2e` | `#f1f0f7` |
| `fg.muted` | `#5d5b72` | `#aba9c0` |
| `fg.disabled` | `#9d9bad` | `#6b6982` |
| `border` | `#e5e4ec` | `#302f44` |
| `accent` | `#6d3bef` | `#b7a1ff` |
| `accent.fg` | `#ffffff` | `#1b1a2e` |
| `accent.strong` | `#5527c9` | `#cbbcff` |
| `fg.marca` | `#6d3bef` | `#8b63f5` |
| `bg.mapActive` | `#9b7bf4` | `#7257d6` |
| `bg.mapActiveHover` | `#5527c9` | `#b7a1ff` |

O `bg` (sem sufixo) é novo no nosso tema. Nenhum componente nosso o usa, mas a linha de tabela do
Chakra usa: no escuro, a tabela de "Conectar sua IA" aparece hoje em preto quase puro.

**Duas diferenças em relação ao quadro que aprovei:**

- **Botões no escuro.** O quadro previa fundo `#7a4ff2` com texto branco. Aqui são violeta claro com
  texto em tinta (D-COR-3).
- **O mapa.** O quadro mostra um lilás bem claro com a sigla de cada estado sempre visível. As siglas
  são outro item da proposta e não entram agora. Sem elas, aquele lilás teria 1,6:1 sobre o branco, e
  o mapa quase sumiria. O tom daqui passa de 3:1. Quando as siglas entrarem, dá para clarear.

## 5. Passo 1 — `_light` no lugar de `base` (commit 1)

**5.1 Primeiro o teste, para vê-lo falhar.** Crie `auli-frontend/src/theme/system.test.ts`:

```ts
import { describe, expect, it } from "vitest";
import { system } from "./system";

const cores = system.tokens.allTokens.filter((t) => t.name.startsWith("colors."));

describe("tokens de cor", () => {
  // O tema padrão do Chakra declara `fg`, `border`, `bg.subtle`… com `_light`, e o merge junta as
  // chaves: um `base` nosso fica ao lado do `_light` dele e perde no modo claro, sem erro nenhum.
  it("nenhum token tem `base` e `_light` juntos (o `_light` do Chakra venceria o nosso `base`)", () => {
    const disputados = cores
      .filter((t) => {
        const condicoes = t.extensions.conditions ?? {};
        return "base" in condicoes && "_light" in condicoes;
      })
      .map((t) => t.name);
    expect([...new Set(disputados)]).toEqual([]);
  });
});
```

Rode `npx vitest run src/theme`. Tem de falhar e listar os sete tokens da §2.

**5.2 A correção.** Uma troca mecânica, em `auli-frontend/`:

```sh
sed -i -E 's/\bbase:/_light:/g' src/theme/system.js
npx prettier --write src/theme/system.js
```

São 31 trocas, todas dentro de `semanticTokens` (as sombras inclusive, por coerência).

**5.3 O comentário do topo e a documentação:**

````diff
diff --git a/auli-frontend/src/theme/system.js b/auli-frontend/src/theme/system.js
index a4a8f9b..d46b046 100644
--- a/auli-frontend/src/theme/system.js
+++ b/auli-frontend/src/theme/system.js
@@ -2,8 +2,10 @@ import { createSystem, defaultConfig, defineConfig } from "@chakra-ui/react";
 
 // Single source of truth for color. Primitives are the raw palette (seeded from
 // DESIGN.md); semantic tokens are what components consume, and carry both a
-// light (`base`) and `_dark` value so color mode is a data change, not a code
-// change. See THEME.md for the token vocabulary and the literal→token mapping.
+// light (`_light`) and `_dark` value so color mode is a data change, not a code
+// change. Never `base`: Chakra's own theme declares `_light` for `fg`, `border`,
+// `bg.subtle`…, the merge keeps both keys, and `_light` wins (D-COR-1). See
+// THEME.md for the token vocabulary and the literal→token mapping.
 const config = defineConfig({
   theme: {
     tokens: {
diff --git a/auli-frontend/DESCRIPTION.md b/auli-frontend/DESCRIPTION.md
index c7cb00d..8d2e48f 100644
--- a/auli-frontend/DESCRIPTION.md
+++ b/auli-frontend/DESCRIPTION.md
@@ -514,7 +514,7 @@ What a state tab hands to the sections inside it.
 Color is centralized in a single source of truth,
 [src/theme/system.js](src/theme/system.js), built with Chakra v3's
 `createSystem`/`defineConfig`. It defines a small set of **semantic tokens**
-(`bg.app`, `fg.muted`, `accent`, `border`, …), each carrying a light (`base`)
+(`bg.app`, `fg.muted`, `accent`, `border`, …), each carrying a light (`_light`)
 and a `_dark` value, so color mode is a data change rather than per-component
 conditionals. Shadow tokens live here too (e.g. `focusRing`), keeping raw color values out of
 components. Components consume tokens only — never raw color literals — and a
diff --git a/auli-frontend/THEME.md b/auli-frontend/THEME.md
index 694d1a0..57b1829 100644
--- a/auli-frontend/THEME.md
+++ b/auli-frontend/THEME.md
@@ -2,9 +2,15 @@
 
 This project has **one source of truth for color**: [`src/theme/system.js`](src/theme/system.js).
 Components never use raw color literals — they consume **semantic tokens**, which
-carry both a light (`base`) and a `_dark` value, so color mode is a data change,
+carry both a light (`_light`) and a `_dark` value, so color mode is a data change,
 not a code change.
 
+Always write `_light`, never `base`. Chakra's default theme declares `fg`,
+`fg.muted`, `fg.inverted`, `bg.subtle`, `bg.inverted`, `border` and
+`border.inverted` with `_light`; merging keeps both keys and `_light` wins, so a
+`base` of ours is silently ignored in light mode.
+[`src/theme/system.test.ts`](src/theme/system.test.ts) fails if it happens again.
+
 A lint rule (`no-restricted-syntax` in [`eslint.config.js`](eslint.config.js))
 **fails the build** on any raw hex / `rgb()` / `hsl()` literal inside
 `src/**/*.{jsx,tsx}`. Raw values are allowed only in `src/theme/system.js` (the
````

Rode de novo: o teste passa. Commit:
`fix(tema): tokens claros em _light, que o tema padrão do Chakra sobrescrevia`.

**Portão 1.**

## 6. Passo 2 — a paleta e o logotipo (commit 2)

**6.1 `src/theme/system.js`, inteiro:**

```js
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
```

**6.2 `src/ui/Marca.tsx`, novo:**

```tsx
/**
 * O logotipo do Auli, no desenho de `ícones/files/auli-icone-tinta-violeta/auli-wordmark-*.svg`.
 * Embutido, e não `<img>`, para as duas cores virem dos tokens: um arquivo só, certo nos dois modos.
 */
export const Marca = ({ altura = 24 }: { altura?: number }) => (
  <svg
    viewBox="4.75 13 144 86"
    height={altura}
    role="img"
    aria-label="Auli"
    fill="none"
    strokeWidth={11}
    strokeLinecap="round"
    strokeLinejoin="round"
    style={{ display: "block" }}
  >
    <g stroke="var(--chakra-colors-fg-marca)">
      <polyline points="14,86 34,26 54,86" />
      <line x1="21" y1="67" x2="47" y2="67" />
    </g>
    <g stroke="var(--chakra-colors-fg)">
      <path d="M 66 54 V 70 A 16 16 0 0 0 98 70 V 54" />
      <line x1="98" y1="54" x2="98" y2="86" />
      <line x1="118" y1="26" x2="118" y2="86" />
      <line x1="138" y1="54" x2="138" y2="86" />
    </g>
    <circle cx="138" cy="33" r="7.5" fill="var(--chakra-colors-fg-marca)" />
  </svg>
);
```

**6.3 `src/theme/system.test.ts`, inteiro** (entra a conferência de contraste):

```ts
import { describe, expect, it } from "vitest";
import { system } from "./system";

type Modo = "_light" | "_dark";

/** O hex de um token num modo, seguindo as referências (`{colors.ink}`) até o primitivo. */
const hex = (nome: string, modo: Modo): string => {
  const token = system.tokens.getByName(`colors.${nome}`);
  const valor: string = token?.extensions.conditions?.[modo] ?? token?.originalValue;
  return valor.startsWith("{") ? hex(valor.slice("{colors.".length, -1), modo) : valor;
};

/** Luminância relativa e razão de contraste da WCAG 2.x. */
const luminancia = (cor: string) => {
  const [r, g, b] = [1, 3, 5]
    .map((i) => parseInt(cor.slice(i, i + 2), 16) / 255)
    .map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const contraste = (a: string, b: string) => {
  const [claro, escuro] = [luminancia(a), luminancia(b)].sort((x, y) => y - x);
  return (claro + 0.05) / (escuro + 0.05);
};

describe("tokens de cor", () => {
  // O tema padrão do Chakra declara `fg`, `border`, `bg.subtle`… com `_light`, e o merge junta as
  // chaves: um `base` nosso fica ao lado do `_light` dele e perde no modo claro, sem erro nenhum.
  it("nenhum token tem `base` e `_light` juntos (o `_light` do Chakra venceria o nosso `base`)", () => {
    const disputados = system.tokens.allTokens
      .filter((t) => {
        const condicoes = t.extensions.conditions ?? {};
        return t.name.startsWith("colors.") && "base" in condicoes && "_light" in condicoes;
      })
      .map((t) => t.name);
    expect([...new Set(disputados)]).toEqual([]);
  });

  // [cor, fundo, mínimo]: os pares que o app usa de fato. Texto pede 4,5:1 (WCAG 1.4.3); desenho
  // que informa, 3:1 (1.4.11).
  const PARES: [string, string, number][] = [
    ["fg", "bg.app", 4.5],
    ["fg", "bubble.user", 4.5],
    ["fg.muted", "bg.app", 4.5],
    ["fg.muted", "bg.canvas", 4.5],
    ["fg.muted", "bg.subtle", 4.5],
    ["fg.muted", "bg.resumo", 4.5],
    ["accent", "bg.app", 4.5],
    ["accent", "bg.canvas", 4.5],
    ["accent", "bg.resumo", 4.5],
    ["accent.fg", "accent", 4.5],
    ["accent.fg", "accent.strong", 4.5],
    ["accent.strong", "bg.resumo", 4.5],
    ["accent.strong", "bg.navActive", 4.5],
    ["fg.mapLabel", "bg.mapActiveHover", 4.5],
    ["bg.mapActive", "bg.canvas", 3],
    ["fg.marca", "bg.canvas", 3],
  ];

  it.each(PARES)("%s sobre %s passa de %d:1 nos dois modos", (cor, fundo, minimo) => {
    for (const modo of ["_light", "_dark"] as const) {
      expect(contraste(hex(cor, modo), hex(fundo, modo)), modo).toBeGreaterThanOrEqual(minimo);
    }
  });
});
```

**6.4 Os componentes.** O logotipo no cabeçalho, o hover pelo token semântico e quatro cores que
estavam fora do vocabulário:

- `accent.fg.muted`, na Legislação: esse token não existe, e o texto herdava a cor principal.
- `bg.muted`, duas vezes nas abas de estado: cinza do Chakra.
- `blue.solid`, na notificação de carregamento: azul do Chakra.

O `_active` do botão de enviar sai porque ficaria igual ao hover.

````diff
diff --git a/auli-frontend/src/app/AbasDeEstado.tsx b/auli-frontend/src/app/AbasDeEstado.tsx
index ba9a644..6fc7a01 100644
--- a/auli-frontend/src/app/AbasDeEstado.tsx
+++ b/auli-frontend/src/app/AbasDeEstado.tsx
@@ -145,7 +145,7 @@ export const AbasDeEstado = ({
                   as="span"
                   fontWeight="700"
                   fontSize="11px"
-                  bg={ativa ? "accent" : "bg.muted"}
+                  bg={ativa ? "accent" : "bg.subtle"}
                   color={ativa ? "accent.fg" : "fg.muted"}
                   borderRadius="5px"
                   px={1.5}
@@ -176,7 +176,7 @@ export const AbasDeEstado = ({
                   boxSize="18px"
                   borderRadius="4px"
                   color="fg.muted"
-                  _hover={{ bg: "bg.muted", color: "fg" }}
+                  _hover={{ bg: "bg.overlay", color: "fg" }}
                   // Com o sinal no lugar do ×, só fecha com o × à vista (mouse sobre a aba).
                   pointerEvents={sinal ? "none" : undefined}
                   css={sinal ? comMouseNaAba({ pointerEvents: "auto" }) : undefined}
diff --git a/auli-frontend/src/app/AppHeader.tsx b/auli-frontend/src/app/AppHeader.tsx
index 70a8e06..5a8da6e 100644
--- a/auli-frontend/src/app/AppHeader.tsx
+++ b/auli-frontend/src/app/AppHeader.tsx
@@ -1,7 +1,8 @@
-import { Box, Flex, Text, chakra } from "@chakra-ui/react";
+import { Box, Flex, chakra } from "@chakra-ui/react";
 import type { ReactNode } from "react";
 import { LuPanelLeft } from "react-icons/lu";
 import { ColorModeButton } from "../ui/color-mode";
+import { Marca } from "../ui/Marca";
 import { Tooltip } from "../ui/tooltip";
 import { MenuDoUsuario } from "./MenuDoUsuario";
 import { HEADER_HEIGHT, SIDEBAR_WIDTH, Z } from "../ui/layout";
@@ -86,19 +87,9 @@ export const AppHeader = ({
                 </chakra.button>
               </Tooltip>
             )}
-            <Text
-              as="span"
-              fontSize="20px"
-              fontWeight="700"
-              letterSpacing="-0.02em"
-              color="fg"
-              pl={{ base: 1, md: 0 }}
-              flexShrink={0}
-              title={subtitle}
-              fontFamily='"SF Pro Display", system-ui, -apple-system, BlinkMacSystemFont, sans-serif'
-            >
-              Auli
-            </Text>
+            <Box as="span" pl={{ base: 1, md: 0 }} flexShrink={0} title={subtitle}>
+              <Marca />
+            </Box>
           </Flex>
           {children}
         </Flex>
diff --git a/auli-frontend/src/app/ErrorBoundary.tsx b/auli-frontend/src/app/ErrorBoundary.tsx
index 2043f62..50f5915 100644
--- a/auli-frontend/src/app/ErrorBoundary.tsx
+++ b/auli-frontend/src/app/ErrorBoundary.tsx
@@ -51,7 +51,7 @@ export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundarySt
             <Button
               bg="accent"
               color="accent.fg"
-              _hover={{ bg: "brand.600" }}
+              _hover={{ bg: "accent.strong" }}
               onClick={this.handleReload}
             >
               Recarregar
diff --git a/auli-frontend/src/index.css b/auli-frontend/src/index.css
index 70cc199..7405bc9 100644
--- a/auli-frontend/src/index.css
+++ b/auli-frontend/src/index.css
@@ -72,7 +72,7 @@ a {
 }
 
 a:hover {
-  color: var(--chakra-colors-brand-600);
+  color: var(--chakra-colors-accent-strong);
 }
 
 /* Button reset */
diff --git a/auli-frontend/src/secoes/chat/Input.tsx b/auli-frontend/src/secoes/chat/Input.tsx
index 2ec0c17..6a4800c 100644
--- a/auli-frontend/src/secoes/chat/Input.tsx
+++ b/auli-frontend/src/secoes/chat/Input.tsx
@@ -121,9 +121,8 @@ export const Input = ({
           aria-label="Enviar pesquisa"
           bg="accent"
           color="accent.fg"
-          _hover={{ bg: "brand.600" }}
+          _hover={{ bg: "accent.strong" }}
           _disabled={{ bg: "border", color: "fg.disabled", cursor: "not-allowed" }}
-          _active={{ bg: "brand.700" }}
           transition="background 0.15s ease"
           disabled={loading || !valid}
           onClick={() => onEnviar(prompt)}
diff --git a/auli-frontend/src/secoes/downloads/DownloadsList.tsx b/auli-frontend/src/secoes/downloads/DownloadsList.tsx
index 31508e3..71624c5 100644
--- a/auli-frontend/src/secoes/downloads/DownloadsList.tsx
+++ b/auli-frontend/src/secoes/downloads/DownloadsList.tsx
@@ -89,7 +89,7 @@ export function DownloadsList() {
                       size="md"
                       bg="accent"
                       color="accent.fg"
-                      _hover={{ bg: "brand.600" }}
+                      _hover={{ bg: "accent.strong" }}
                     >
                       <a href={zipHref(atual)} download>
                         <MdFileDownload />
diff --git a/auli-frontend/src/secoes/home/Navegacao.tsx b/auli-frontend/src/secoes/home/Navegacao.tsx
index 5ee5720..f89e890 100644
--- a/auli-frontend/src/secoes/home/Navegacao.tsx
+++ b/auli-frontend/src/secoes/home/Navegacao.tsx
@@ -113,7 +113,7 @@ const NavItem = ({
       fontFamily="body"
       fontWeight={isActive ? "600" : "500"}
       textAlign="left"
-      // Ativa: fundo azul (`bg.navActive`) e texto em `accent.strong`, sem barra lateral. O
+      // Ativa: fundo violeta (`bg.navActive`) e texto em `accent.strong`, sem barra lateral. O
       // `bg.subtle` de antes era quase da cor do `bg.app` da sidebar e o destaque sumia no claro.
       color={item.disabled ? "fg.disabled" : isActive ? "accent.strong" : "fg.muted"}
       bg={isActive ? "bg.navActive" : "transparent"}
diff --git a/auli-frontend/src/secoes/legislacao/LegislacaoList.tsx b/auli-frontend/src/secoes/legislacao/LegislacaoList.tsx
index 7bc5d81..336c77e 100644
--- a/auli-frontend/src/secoes/legislacao/LegislacaoList.tsx
+++ b/auli-frontend/src/secoes/legislacao/LegislacaoList.tsx
@@ -61,7 +61,7 @@ function ItemDispositivo({ d, terms }: { d: Dispositivo; terms: string[] }) {
         <Text
           fontSize="0.8rem"
           fontWeight="700"
-          color="accent.fg.muted"
+          color="fg.muted"
           w="7.5rem"
           flexShrink={0}
           pt="1px"
diff --git a/auli-frontend/src/secoes/servicos/ServicosList.tsx b/auli-frontend/src/secoes/servicos/ServicosList.tsx
index c68639c..bb7d64f 100644
--- a/auli-frontend/src/secoes/servicos/ServicosList.tsx
+++ b/auli-frontend/src/secoes/servicos/ServicosList.tsx
@@ -132,7 +132,7 @@ export function ServicosList() {
                 border="1px solid"
                 borderColor={activeName === ts.tipo ? "accent" : "border"}
                 borderRadius="md"
-                _hover={{ bg: activeName === ts.tipo ? "brand.600" : "bg.subtle" }}
+                _hover={{ bg: activeName === ts.tipo ? "accent.strong" : "bg.subtle" }}
               >
                 {ts.tipo}
               </Button>
diff --git a/auli-frontend/src/ui/toaster.tsx b/auli-frontend/src/ui/toaster.tsx
index c0bbe67..0d04af2 100644
--- a/auli-frontend/src/ui/toaster.tsx
+++ b/auli-frontend/src/ui/toaster.tsx
@@ -18,11 +18,7 @@ export const Toaster = () => {
       <ChakraToaster toaster={toaster} insetInline={{ mdDown: "4" }}>
         {(toast) => (
           <Toast.Root width={{ md: "sm" }}>
-            {toast.type === "loading" ? (
-              <Spinner size="sm" color="blue.solid" />
-            ) : (
-              <Toast.Indicator />
-            )}
+            {toast.type === "loading" ? <Spinner size="sm" color="accent" /> : <Toast.Indicator />}
             <Stack gap="1" flex="1" maxWidth="100%">
               {toast.title && <Toast.Title>{toast.title}</Toast.Title>}
               {toast.description && <Toast.Description>{toast.description}</Toast.Description>}
````

**6.5 A documentação:**

````diff
diff --git a/auli-frontend/DESIGN.md b/auli-frontend/DESIGN.md
index 9474944..403575e 100644
--- a/auli-frontend/DESIGN.md
+++ b/auli-frontend/DESIGN.md
@@ -275,6 +275,10 @@ components:
 
 # Apple Design Analysis
 
+> **Cores substituídas em dezembro de 2026 (D-COR-2).** O azul e os cinzas descritos aqui não são
+> mais os do app: a paleta é a da marca do Auli, tinta e violeta, em [THEME.md](THEME.md). O resto
+> (tipografia, espaçamento, raios) segue como referência.
+
 ## Overview
 
 Apple's web presence is a masterclass in **reverent product photography framed by near-invisible UI**. Every page is a stack of edge-to-edge product "tiles" — alternating light and dark canvases, each centered on a hero headline, a one-line tagline, two tiny blue pill CTAs, and an impossibly crisp product render. Nothing competes with the product. Typography is confident but quiet; color is either pure white, an off-white parchment, or a near-black tile; interactive elements are a single, quiet blue.
diff --git a/auli-frontend/THEME.md b/auli-frontend/THEME.md
index 57b1829..81b50b5 100644
--- a/auli-frontend/THEME.md
+++ b/auli-frontend/THEME.md
@@ -37,6 +37,13 @@ Inside shorthand strings or plain CSS, use the emitted CSS variable
 body { background: var(--chakra-colors-bg-app); color: var(--chakra-colors-fg); }
 ```
 
+The palette is the Auli brand's, ink and violet, not a neutral grey plus an
+action blue: the reference is
+[`ícones/files/auli-icone-tinta-violeta/LEIAME.md`](../ícones/files/auli-icone-tinta-violeta/LEIAME.md).
+[`src/theme/system.test.ts`](src/theme/system.test.ts) checks the contrast of
+every text/background pair the app uses, in both modes. Changing a color means
+running it; adding a pair means adding a line there.
+
 ## Semantic token vocabulary
 
 Keep this set small. If you need a new role, add it here and to `system.js` —
@@ -44,29 +51,33 @@ don't reach for a raw value or an off-list Chakra default.
 
 | Token | Role | Light | Dark |
 | --- | --- | --- | --- |
-| `bg.canvas` | Card / surface background | `#ffffff` | `#1d1d1f` |
-| `bg.app` | App / page background | `#f5f5f7` | `#000000` |
-| `bg.subtle` | Subtle fill (scrollbar track, row hover) | `#f1f5f9` | `#272729` |
+| `bg` | Not for our components: the fallback Chakra's own recipes use (table rows, radio). Same as `bg.canvas` | `#ffffff` | `#1b1a28` |
+| `bg.canvas` | Card / surface background | `#ffffff` | `#1b1a28` |
+| `bg.app` | App / page background | `#f6f6f9` | `#131220` |
+| `bg.subtle` | Subtle fill (scrollbar track, row hover) | `#eeedf4` | `#262539` |
 | `bg.inverted` | Header / nav (black in **both** modes) | `#000000` | `#000000` |
 | `bg.overlay` | Translucent hover overlay on any surface | `rgba(0,0,0,.06)` | `rgba(255,255,255,.1)` |
 | `bg.highlight` | Search-term highlight (`<mark>`) — translucent, so it reads on any surface. Amber, not `accent`: marked text in the link color would read as clickable | `rgba(250,204,21,.45)` | `rgba(250,204,21,.28)` |
 | `bg.scrollCue` | Edge shadow of the section list (sidebar/drawer) while it has more items past the edge — dark in light mode, light in dark mode, where a black shadow would vanish | `rgba(15,23,42,.18)` | `rgba(255,255,255,.16)` |
-| `bg.navActive` | Fill of the **active** item in the section list (sidebar/drawer), with `accent.strong` text (≥ 4.5:1 in both modes) | `#dbeafe` | `#172a42` |
-| `bg.mapInactive` | Brazil map: inert / unavailable state fill | `#e2e8f0` | `#9aa0a6` |
-| `bg.mapActive` | Brazil map: selectable state fill | `#3f9df2` | `#3f9df2` |
-| `bg.mapActiveHover` | Brazil map: hover/focus fill | `#2dd4bf` | `#2dd4bf` |
-| `fg` | Primary text | `#1d1d1f` | `#ffffff` |
-| `fg.muted` | Secondary / muted text | `#64748b` | `#cccccc` |
-| `fg.disabled` | Label of an **inert** control (a collection the entity lacks). A visible step below `muted`, which is the unselected-but-clickable color — low contrast on purpose, since the dimming *is* the affordance (WCAG 1.4.3 exempts inactive components) | `#94a3b8` | `#7d7d82` |
+| `bg.resumo` | Tint of the brand violet: the answer's Resumo block, the open type selector, the highlighted source | `#f4f1fe` | `#28234a` |
+| `bg.navActive` | Fill of the **active** item in the section list (sidebar/drawer), with `accent.strong` text | `#e9e3fd` | `#2c2750` |
+| `bg.mapInactive` | Brazil map: inert / unavailable state fill | `#e5e4ec` | `#2f2e42` |
+| `bg.mapActive` | Brazil map: selectable state fill (≥ 3:1 on `bg.canvas`, WCAG 1.4.11) | `#9b7bf4` | `#7257d6` |
+| `bg.mapActiveHover` | Brazil map: hover/focus fill | `#5527c9` | `#b7a1ff` |
+| `fg` | Primary text | `#1b1a2e` | `#f1f0f7` |
+| `fg.muted` | Secondary / muted text | `#5d5b72` | `#aba9c0` |
+| `fg.disabled` | Label of an **inert** control (a collection the entity lacks). A visible step below `muted`, which is the unselected-but-clickable color — low contrast on purpose, since the dimming *is* the affordance (WCAG 1.4.3 exempts inactive components) | `#9d9bad` | `#6b6982` |
 | `fg.inverted` | Text on inverted/black surfaces | `#ffffff` | `#ffffff` |
 | `fg.invertedMuted` | Muted text on inverted surfaces (header subtitle) | `rgba(255,255,255,.6)` | `rgba(255,255,255,.6)` |
-| `fg.highlight` | Text inside a `<mark>` — the browser default forces near-black, unreadable on a dark surface | `#1d1d1f` | `#ffffff` |
-| `fg.mapLabel` | Brazil map: UF label over the hover fill | `#083344` | `#083344` |
-| `border` | All borders / hairlines | `#e2e8f0` | `#2a2a2c` |
+| `fg.highlight` | Text inside a `<mark>` — the browser default forces near-black, unreadable on a dark surface | `#1b1a2e` | `#ffffff` |
+| `fg.mapLabel` | Brazil map: UF label over the hover fill | `#ffffff` | `#1b1a2e` |
+| `fg.marca` | The violet of the Auli wordmark ([`Marca`](src/ui/Marca.tsx)). Not `accent`: in dark mode the brand has its own shade | `#6d3bef` | `#8b63f5` |
+| `border` | All borders / hairlines | `#e5e4ec` | `#302f44` |
 | `border.inverted` | Hairline on inverted/black surfaces | `rgba(255,255,255,.12)` | `rgba(255,255,255,.12)` |
-| `accent` | Action blue (links, primary buttons) | `#0066cc` | `#2997ff` |
-| `accent.fg` | Text/icon on an accent fill | `#ffffff` | `#ffffff` |
-| `bubble.user` | Chat: the user's message bubble | `#dbeafe` | `#1e3a5f` |
+| `accent` | The brand violet: links, primary buttons, focus | `#6d3bef` | `#b7a1ff` |
+| `accent.fg` | Text/icon on an `accent` fill. Dark ink in dark mode, where `accent` is light | `#ffffff` | `#1b1a2e` |
+| `accent.strong` | One step past `accent`: hover of buttons and links, small text on `bg.resumo` / `bg.navActive` | `#5527c9` | `#cbbcff` |
+| `bubble.user` | Chat: the user's message bubble | `#e9e3fd` | `#332c5c` |
 
 Some of these are **flat 2-level leaves** where a 3-level name would read better
 (`fg.highlight`, not `fg.highlight.text`; `fg.inverted`/`fg.invertedMuted` rather
@@ -78,7 +89,7 @@ There are also two **semantic shadow** tokens:
 
 | Token | Role | Light | Dark |
 | --- | --- | --- | --- |
-| `focusRing` | Accent focus ring for text inputs (`boxShadow="focusRing"`) | `0 0 0 3px rgba(0,102,204,.15)` | `0 0 0 3px rgba(41,151,255,.25)` |
+| `focusRing` | Accent focus ring for text inputs (`boxShadow="focusRing"`) | `0 0 0 3px rgba(109,59,239,.15)` | `0 0 0 3px rgba(183,161,255,.25)` |
 | `cardHover` | Subtle lift on hoverable cards (the state-selection cards) | `0 4px 16px rgba(0,0,0,.08)` | `0 4px 16px rgba(0,0,0,.4)` |
 
 > The raw palette these are built from (`brand.*`, `ink`, `neutral.*`, …) lives
diff --git a/docs/auli_code.md b/docs/auli_code.md
index fe0a46e..7d3b477 100644
--- a/docs/auli_code.md
+++ b/docs/auli_code.md
@@ -916,6 +916,22 @@ estado ainda sem estado; escolher chama o `onSelect` da aba.
 - Testes presentes: `SearchInput`, `AsyncContent`, `linkify`, `Input`, `Messages`,
   `api/chat`, `useConversa`, `prompt`, `faqs`, `conteudos`, `camadas` (arquivos `*.test.ts(x)`).
 
+### 4.6.1 Cores da marca — as decisões (D-COR-\*)
+
+O app usava o azul e os cinzas da análise de design da Apple, e a marca é tinta e violeta. No modo
+claro nem isso aparecia por inteiro: sete tokens eram sobrescritos pelo tema padrão do Chakra. O
+estudo é o [Estudo-tema-marca.md](Estudo-tema-marca.md). **Escopo: só o frontend, e só cor e
+logotipo** — tipografia, listas e o desenho da resposta não mudam.
+
+| | O quê | Por quê |
+| --- | --- | --- |
+| **D-COR-1** | O valor claro de todo token semântico é `_light`, nunca `base` | O Chakra declara `_light` em `fg`, `fg.muted`, `fg.inverted`, `bg.subtle`, `bg.inverted`, `border` e `border.inverted`; o merge guarda as duas chaves e `_light` vence, sem erro |
+| **D-COR-2** | A paleta é a da marca: tinta `#1b1a2e`, violeta `#6d3bef` e cinzas da família da tinta. Âmbar (busca), laranja (depende de condição) e vermelho (erro) ficam | Uma cor de ação só, a mesma do ícone |
+| **D-COR-3** | No escuro o `accent` é o violeta claro `#b7a1ff`, com texto em tinta por cima (`accent.fg`) | Como link, tem de ser claro para ler sobre o fundo; e a dupla `accent` + `accent.fg` segue valendo nos botões sem mexer neles. O branco sobre o azul de antes dava 3,0:1 |
+| **D-COR-4** | Hover de botão e de link é `accent.strong`; primitivo (`brand.600`) não entra em componente | O primitivo não tem valor escuro |
+| **D-COR-5** | O logotipo é o componente `Marca`, com o token `fg.marca` | A marca tem o seu próprio tom no escuro (`#8b63f5`), diferente do `accent` |
+| **D-COR-6** | `system.test.ts` confere o contraste dos pares em uso, nos dois modos | A troca de paleta seguinte falha no teste, e não na tela |
+
 ### 4.7 Distinção ativo vs modelado (frontend)
 
 - O frontend é **single-tenant em tempo de execução por deploy**: serve os arquivos de uma
````

**6.6** Guarde este arquivo em `docs/Estudo-tema-marca.md`: a §4.6.1 do `auli_code.md` aponta para ele.

Commit: `feat(tema): paleta e logotipo da marca, tinta e violeta`.

## 7. Verificação

**O que já rodou, na cópia com os dois commits:**

- `typecheck`, `lint`, `format:check` e `build` limpos em cada commit.
- Testes: 409 passam depois do commit 1 e 425 depois do commit 2, com 6 pulados. Os 6 já eram pulados
  antes, e nenhum teste existente precisou mudar.
- Mutações: `base` de volta derruba o primeiro teste; branco no `accent.fg` do escuro derruba dois
  pares; o cinza antigo no `fg.muted` derruba três.
- No Chromium, com a API e os dados simulados, claro e escuro: chat (início, resposta, menu do tipo),
  Serviços, Consultas, Legislação, "Conectar sua IA", Sobre, menu do usuário, mapa com hover e a tela
  inicial em 390 px.

**O que não foi conferido na tela:**

- FAQs, Conteúdos, Minhas Notas e Downloads com dados reais. Usam os mesmos tokens, mas não os vi.
- Acórdãos, que divide os componentes com Consultas.
- Safari e iOS.

**Contraste medido (mínimo 4,5 para texto, 3 para desenho):**

| Par | Claro | Escuro |
| --- | --- | --- |
| `fg` sobre `bg.app` | 15,8 | 16,3 |
| `fg.muted` sobre `bg.app` | 6,1 | 8,1 |
| `fg.muted` sobre `bg.subtle` | 5,6 | 6,5 |
| `fg.muted` sobre `bg.resumo` | 5,9 | 6,4 |
| `accent` sobre `bg.app` | 5,5 | 8,4 |
| `accent` sobre `bg.canvas` | 6,0 | 7,8 |
| `accent.fg` sobre `accent` | 6,0 | 7,7 |
| `accent.fg` sobre `accent.strong` | 8,3 | 9,9 |
| `accent.strong` sobre `bg.resumo` | 7,5 | 8,5 |
| `accent.strong` sobre `bg.navActive` | 6,7 | 8,0 |
| `fg.mapLabel` sobre `bg.mapActiveHover` | 8,3 | 7,7 |
| `bg.mapActive` sobre `bg.canvas` | 3,2 | 3,3 |
| `fg.marca` sobre `bg.canvas` | 6,0 | 4,2 |

## 8. Portões

1. **Depois do passo 1:** o teste falhou antes e passa depois, com os sete tokens listados.
2. **Depois do passo 2:** eu olho no navegador, claro e escuro, em especial o que a §7 diz que não foi
   conferido.
3. **Antes do push e do deploy:** minha confirmação.

## 9. Fora deste estudo

Anotado para não se perder. Não faça agora:

- **Os outros itens da proposta de design:** a resposta como verbete, a folha única, o padrão único
  de lista, a escala de seis tamanhos com a Figtree, os ícones de um só traço e as siglas no mapa.
- **Os outros arquivos do ícone.** O `LEIAME.md` recomenda favicon SVG, `apple-touch-icon` e
  `theme-color` no `index.html`. Hoje só o `favicon.ico` está em `public/`.
- **O cinza do Chakra no hover dos botões `outline` sem cor própria**, como o "Ler" dos manuais. Vem
  de `gray.subtle`, que não é nosso token. É um tom quase igual e só aparece com o mouse em cima.
- **Código sem uso no tema**, que já estava lá: o primitivo `neutral.700`, o token `fg.invertedMuted`
  e a sombra `cardHover`. Trocar a cor deles não muda nada na tela; apagar é decisão à parte.
