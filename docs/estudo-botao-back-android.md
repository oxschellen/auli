# estudo-botao-back-android — o botão Voltar do Android sai do Auli

**Data:** 28/12/2026 · **Status:** implementado em 29/12/2026 (frontend v0.1.93), conferido num
aparelho Android. O que saiu diferente da proposta está na §10.
**Base:** `main` em `b09e36e` (28/12/2026, #318), frontend v0.1.92.
**Leitura prévia:** `auli-frontend/src/app/abas.ts`, `src/secoes/home/Home.tsx`,
`src/ui/Sobreposicao.tsx`, `src/secoes/chat/SelectQuestionType.tsx` e `src/test/setup.ts`.

> Documento para o Claude Code. Trabalhe **um passo de cada vez** e confirme comigo (Carlos) nos
> portões marcados. Branch nova a partir do `main`; nada de push ou merge sem confirmação.
>
> **Revise o código antes de aplicar.** Ele compila e passa nos testes sobre a base acima, mas outras
> mudanças foram commitadas no Auli antes desta entrega e podem ter mexido nos mesmos arquivos. Não
> cole nem force o patch: faça primeiro a revisão da §2. Onde houver diferença, **o repositório
> vence** e o código daqui se adapta a ele.

---

## 1. O pedido e a resposta curta

No Android, o botão Voltar fecha o Auli, em qualquer tela.

A causa: o app não tem rotas. A seção, a aba de estado e os painéis abertos são só estado do React, e
nada entra no histórico do navegador. O Android procura uma página anterior, não acha e sai.

A correção põe cada mudança de tela no histórico, sem mudar a URL. Um arquivo novo
(`src/lib/voltar.ts`) concentra a regra, e quatro arquivos passam a usá-lo. Servidor, contrato, dados
e scripts não mudam.

## 2. Antes de aplicar: a revisão (portão humano)

### 2.1 O que mudou desde a base

```bash
git log --oneline b09e36e..main -- auli-frontend
git diff b09e36e..main -- \
  auli-frontend/src/app/abas.ts \
  auli-frontend/src/app/AbasDeEstado.tsx \
  auli-frontend/src/secoes/home/Home.tsx \
  auli-frontend/src/ui/Sobreposicao.tsx \
  auli-frontend/src/secoes/chat/SelectQuestionType.tsx \
  auli-frontend/src/test/setup.ts
git status --short && git branch -a
```

Olhe também o que está sem commit e as branches locais: a base acima é a do GitHub. O trabalho de tema
e marca, do mesmo dia, é um candidato a ter mexido nesses arquivos.

**Se `src/lib/voltar.ts` já existir**, a primeira versão do patch (28/12, de manhã) foi aplicada. Ela
não cobria a lista do tipo de consulta. Parta dela e leve só a diferença: o parâmetro `aberta` do
`useVoltarFecha`, o `SelectQuestionType.tsx`, os quatro testes da lista e o parágrafo do
`auli_code.md`.

### 2.2 O que o código supõe

Confira cada linha no `main` atual. Se alguma não valer mais, pare e me diga antes de adaptar.

| Suposição | Onde | Se mudou |
| --- | --- | --- |
| Toda troca de aba de estado passa pelo `useAbas`, e um estado abre numa aba só | `app/abas.ts` | O `useVoltar("aba", …)` acompanha quem guardar a aba ativa |
| Toda troca de seção passa pelo `selectTab`, e a seção mora em `escolhida` | `secoes/home/Home.tsx` | O `useVoltar` vai para onde a seção morar |
| A `Sobreposicao` só está montada enquanto a camada está aberta | `ui/Sobreposicao.tsx` | Passar `aberta` ao `useVoltarFecha`, como no `SelectQuestionType` |
| A lista do tipo de consulta fecha no `mousedown` fora dela | `secoes/chat/SelectQuestionType.tsx` | Manter a regra da D-VOLTAR-7: fechar **depois** do clique |
| Ninguém mais usa o histórico do navegador | busca abaixo | Conciliar: dois donos do `history.state` se apagam |
| O React tem `useEffectEvent` (já usado na `Sobreposicao`) | `package.json` | — |

```bash
cd auli-frontend
# Outro dono do histórico? Hoje: nenhum resultado.
grep -rnE 'popstate|pushState|replaceState|history\.|location\.hash' src
# Camada ou painel novo que não passa pela Sobreposicao? O Voltar sairia do app com ele aberto.
grep -rnE 'setAbert|setDrawer|setOpen|position="fixed"|Dialog|Drawer|Popover' src --include=*.tsx
```

Na segunda busca, acordeões (FAQs, serviços, notas) não contam: o Voltar não os fecha, de propósito.

**Portão:** mostre-me o resultado da revisão, com o que precisou ser adaptado, antes do passo 1 da §6.

## 3. O comportamento

| Onde a pessoa está | O que o Voltar faz |
| --- | --- |
| Menu de seções, Minhas perguntas, log, código do usuário ou tipo de consulta aberto | Fecha, e a tela embaixo não muda |
| Numa seção aberta a partir de outra | Volta à seção anterior |
| Num estado aberto a partir de outro | Volta ao estado anterior, na seção em que ele estava |
| No primeiro estado escolhido no mapa | Volta ao mapa; a aba do estado continua aberta |
| Na primeira tela | Sai do Auli, como antes |

## 4. Decisões propostas (D-VOLTAR-\*)

| Id | Decisão | Por quê |
| --- | --- | --- |
| **D-VOLTAR-1** | Uma entrada no histórico por mudança de tela, criada no toque | A alternativa comum (uma entrada fixa, recolocada a cada Voltar) falha: o Chrome pula as entradas criadas sem toque, e o segundo Voltar seguido sairia |
| **D-VOLTAR-2** | A entrada guarda a tela inteira em `history.state`; a URL não muda | A URL com o estado (D-ABAS-1) ficou de fora em 10/11/2026, e esta entrega não a reabre |
| **D-VOLTAR-3** | A camada aberta ocupa uma entrada, e a seção escolhida no menu toma o lugar dela | Quem escolheu FAQs no menu quer voltar à seção anterior, não ao menu |
| **D-VOLTAR-4** | Camada fechada pelo ×, pelo Esc ou pelo véu sai do histórico, numa microtarefa depois do commit | Sem isso, sobra um Voltar que não faz nada. No meio do commit, desfaria a camada ou a seção que acabou de entrar |
| **D-VOLTAR-5** | O Voltar passa reto por um estado já fechado | Reabri-lo traria de volta o que a pessoa fechou |
| **D-VOLTAR-6** | Recarregar a página mantém a seção | **Muda o de hoje**, que volta ao Chat. O histórico sobrevive ao recarregar; com a tela no Chat e a entrada em FAQs, os dois divergiriam |
| **D-VOLTAR-7** | A lista do tipo de consulta fecha depois do clique (`click` na captura, com `setTimeout`), e não no `mousedown` | Fechar tira a entrada dela com um `history.back()`, que no meio do toque desfaz o que ele escolheu. A captura é por causa do × da aba de estado, que usa `stopPropagation` |

## 5. O código

Sobre `b09e36e`. Os arquivos novos estão inteiros; os alterados, em diff.

### 5.1 `auli-frontend/src/lib/voltar.ts` (novo)

```ts
import { useEffectEvent, useLayoutEffect } from "react";

/**
 * O botão Voltar (do Android e do navegador). O app não tem rotas: sem isto, trocar de seção ou de
 * estado não entrava no histórico, e o primeiro Voltar saía do Auli.
 *
 * Cada entrada do histórico guarda a tela inteira naquele momento, um campo por parte dela: a aba
 * de estado, a seção de cada estado e a camada aberta. Voltar relê a entrada, e cada parte aplica o
 * seu campo. A URL não muda (D-ABAS-1 ficou de fora).
 *
 * Uma entrada por mudança, criada no toque, e não uma entrada fixa recolocada a cada Voltar: o
 * Chrome pula no Voltar as entradas criadas sem toque do usuário, e o segundo seguido sairia.
 */
type Tela = Record<string, string | null | undefined>;

/** O campo da camada aberta: uma `Sobreposicao` ou a lista do tipo de consulta. */
const CAMADA = "camada";

const tela = (): Tela => history.state ?? {};

/** O valor de `campo` na entrada atual, que sobrevive ao recarregar a página. */
export const lerDaTela = (campo: string) => tela()[campo];

/** Avança para a tela atual com `mudanca`. Saindo de uma camada, ocupa o lugar dela: quem escolheu
 *  a seção no menu volta à seção anterior, não ao menu. */
function avancar(mudanca: Tela) {
  const nova = { ...tela(), [CAMADA]: undefined, ...mudanca };
  if (tela()[CAMADA]) history.replaceState(nova, "");
  else history.pushState(nova, "");
}

function useAoVoltar(tratar: () => void) {
  const aoVoltar = useEffectEvent(tratar);
  useLayoutEffect(() => {
    const ouvir = () => aoVoltar();
    window.addEventListener("popstate", ouvir);
    return () => window.removeEventListener("popstate", ouvir);
  }, []);
}

/** Põe `valor` no histórico a cada mudança e chama `restaurar` quando o Voltar (ou o Avançar) chega
 *  a uma tela em que ele era outro. */
export function useVoltar(
  campo: string,
  valor: string | null,
  restaurar: (valor: string | null) => void,
) {
  useLayoutEffect(() => {
    const atual = tela()[campo];
    if (atual === undefined) history.replaceState({ ...tela(), [campo]: valor }, "");
    else if (atual !== valor) avancar({ [campo]: valor });
  }, [campo, valor]);
  // Aba de estado fechada: sem isto, reabrir o estado cairia na seção em que ele foi fechado.
  // Recarregar a página não passa por aqui, e o campo fica.
  useLayoutEffect(() => () => history.replaceState({ ...tela(), [campo]: undefined }, ""), [campo]);

  useAoVoltar(() => {
    const anterior = tela()[campo];
    if (anterior !== undefined && anterior !== valor) restaurar(anterior);
  });
}

/** Passa reto pela entrada atual, cuja tela não existe mais (a aba do estado foi fechada). Antes
 *  corrige o campo: se não houver para onde voltar, a entrada fica igual ao que está na tela. */
export function passarReto(campo: string, valor: string | null) {
  history.replaceState({ ...tela(), [campo]: valor }, "");
  history.back();
}

/** O Voltar fecha a camada, em vez de trocar a tela embaixo dela. `aberta` é para quem fica montado
 *  também fechado (a lista do tipo de consulta); a `Sobreposicao` só existe aberta. */
export function useVoltarFecha(fechar: () => void, aberta = true) {
  useLayoutEffect(() => {
    if (!aberta) return;
    const minha = crypto.randomUUID();
    avancar({ [CAMADA]: minha });
    return () => {
      // Fechada pelo ×, pelo Esc ou pelo véu, a entrada dela sai do histórico. Depois do commit,
      // porque nele outra camada ou uma seção escolhida pode ocupar o lugar, e aí não há o que tirar.
      queueMicrotask(() => {
        if (tela()[CAMADA] === minha) history.back();
      });
    };
  }, [aberta]);
  useAoVoltar(fechar);
}
```

### 5.2 `auli-frontend/src/app/abas.ts`

```diff
--- a/auli-frontend/src/app/abas.ts
+++ b/auli-frontend/src/app/abas.ts
@@ -1,6 +1,7 @@
 import { useEffect, useState } from "react";
 import { getEntity } from "../contexto/entities";
 import { CHAVES, gravarTexto, lerTexto } from "../lib/storage";
+import { passarReto, useVoltar } from "../lib/voltar";
 
 /**
  * Abas de estado (D-ABAS-5..7, docs/ESTUDO-abas-por-estado.md): vários estados abertos ao mesmo
@@ -103,10 +104,21 @@ export function useAbas() {
 
   useEffect(() => salvarAbas(abas), [abas]);
 
+  const ativar = (chave: string) => setAbas((s) => ({ ...s, ativa: chave }));
+
+  // Pelo estado, e não pela `chave`, que não sobrevive ao recarregar.
+  const estadoAtivo = abas.lista.find((a) => a.chave === abas.ativa)?.entityId ?? null;
+  useVoltar("aba", estadoAtivo, (estado) => {
+    const aberta = abas.lista.find((a) => a.entityId === estado);
+    if (aberta) ativar(aberta.chave);
+    else if (estado === null) setAbas(abrirNova);
+    else passarReto("aba", estadoAtivo);
+  });
+
   return {
     abas,
     abrirNova: () => setAbas(abrirNova),
-    ativar: (chave: string) => setAbas((s) => ({ ...s, ativa: chave })),
+    ativar,
     fechar: (chave: string) => setAbas((s) => fechar(s, chave)),
     escolher: (chave: string, entityId: string) => setAbas((s) => escolher(s, chave, entityId)),
   };
```

### 5.3 `auli-frontend/src/secoes/home/Home.tsx`

```diff
--- a/auli-frontend/src/secoes/home/Home.tsx
+++ b/auli-frontend/src/secoes/home/Home.tsx
@@ -4,6 +4,7 @@ import { Flex, Box, Text, chakra } from "@chakra-ui/react";
 import { MdMenu, MdClose } from "react-icons/md";
 import { useSelectedEntity } from "../../contexto/EntityContext";
 import { useCodigo } from "../../contexto/usuario";
+import { lerDaTela, useVoltar } from "../../lib/voltar";
 import { SIDEBAR_RAIL_WIDTH, SIDEBAR_VAR, SIDEBAR_WIDTH, idDaSidebar } from "../../ui/layout";
 import { Sobreposicao } from "../../ui/Sobreposicao";
 import { secoesDe } from "../registro";
@@ -24,7 +25,9 @@ export const Home = ({ sidebarAberta = true }: { sidebarAberta?: boolean }) => {
   // Visíveis todas, desativadas as que a entidade não tem (ver `secoesDe`).
   const menuItems: MenuItem[] = useMemo(() => secoesDe(entity, temCodigo), [entity, temCodigo]);
 
-  const [escolhida, setEscolhida] = useState("chat");
+  // Do histórico, para que ao recarregar a tela seja a da entrada em que o navegador está.
+  const campo = `secao.${entity.id}`;
+  const [escolhida, setEscolhida] = useState(() => lerDaTela(campo) ?? "chat");
   // Quem sai (D-USR-*) com Minhas Notas aberta volta ao chat: a seção ficou inerte.
   const selectedId = menuItems.some((t) => t.id === escolhida && !t.disabled) ? escolhida : "chat";
   // Painel montado só na primeira ativação e mantido montado depois, para o estado (scroll,
@@ -40,6 +43,7 @@ export const Home = ({ sidebarAberta = true }: { sidebarAberta?: boolean }) => {
     setMountedIds((prev) => (prev.has(id) ? prev : new Set(prev).add(id)));
     setDrawerOpen(false);
   };
+  useVoltar(campo, escolhida, (id) => id && selectTab(id));
 
   // Padrão WAI-ARIA para tabs verticais: ArrowDown/ArrowUp movem e ativam a vizinha HABILITADA,
   // com volta nas pontas (Left/Right como sinônimos). A varredura termina sempre: `chat` e
```

### 5.4 `auli-frontend/src/ui/Sobreposicao.tsx`

```diff
--- a/auli-frontend/src/ui/Sobreposicao.tsx
+++ b/auli-frontend/src/ui/Sobreposicao.tsx
@@ -2,6 +2,7 @@ import { useEffectEvent, useLayoutEffect, useRef } from "react";
 import type { ReactNode, RefObject } from "react";
 import { Box } from "@chakra-ui/react";
 import type { BoxProps } from "@chakra-ui/react";
+import { useVoltarFecha } from "../lib/voltar";
 import { Z } from "./layout";
 
 interface SobreposicaoProps extends BoxProps {
@@ -30,8 +31,8 @@ const irPara = (alvo: HTMLElement | undefined) => {
 
 /**
  * Uma camada sobre o app (I6 do docs/ESTUDO-frontend-organizacao.md): o véu que fecha ao clicar, o
- * Esc que fecha, e o painel por cima — o esqueleto dos dois drawers (seções e "Minhas perguntas")
- * e do modal do log da pergunta.
+ * Esc e o botão Voltar que fecham, e o painel por cima — o esqueleto dos dois drawers (seções e
+ * "Minhas perguntas") e do modal do log da pergunta.
  *
  * **Prende o foco** enquanto está aberta: ao abrir, o foco vai para o primeiro focável do painel;
  * o Tab e o Shift+Tab dão a volta nas pontas; o foco que escapa volta para
@@ -51,6 +52,7 @@ export function Sobreposicao({
   // O `onFechar` costuma ser recriado a cada render; como evento, ele não reinstala os ouvintes —
   // e reinstalá-los puxaria o foco de volta ao primeiro focável a cada render.
   const fechar = useEffectEvent(() => onFechar());
+  useVoltarFecha(onFechar);
 
   // `useLayoutEffect`: a volta do foco acontece no commit, antes de qualquer `requestAnimationFrame`
   // — quem fecha a camada e foca outra coisa no quadro seguinte (o histórico que devolve a pergunta
```

### 5.5 `auli-frontend/src/secoes/chat/SelectQuestionType.tsx`

```diff
--- a/auli-frontend/src/secoes/chat/SelectQuestionType.tsx
+++ b/auli-frontend/src/secoes/chat/SelectQuestionType.tsx
@@ -3,6 +3,7 @@ import { useEffect, useRef, useState } from "react";
 import { MdExpandMore } from "react-icons/md";
 import type { QuestionType } from "./lib/tipoDeConsulta";
 import { useTipos } from "./lib/textoDosTipos";
+import { useVoltarFecha } from "../../lib/voltar";
 import { Z } from "../../ui/layout";
 
 interface SelectQuestionTypeProps {
@@ -19,8 +20,8 @@ interface SelectQuestionTypeProps {
  * linhas e a caixa passava de 220px.
  *
  * A lista é um `radiogroup` de verdade (setas, Tab e leitor de tela continuam funcionando), num
- * painel que abre para CIMA (a caixa fica no pé da tela). Fecha ao escolher, com Esc ou com clique
- * fora.
+ * painel que abre para CIMA (a caixa fica no pé da tela). Fecha ao escolher, com Esc, com o botão
+ * Voltar ou com clique fora.
  */
 export const SelectQuestionType = ({
   questionType,
@@ -30,14 +31,19 @@ export const SelectQuestionType = ({
   const tipos = useTipos();
   const [aberto, setAberto] = useState(false);
   const raiz = useRef<HTMLDivElement>(null);
+  useVoltarFecha(() => setAberto(false), aberto);
 
+  // Fecha DEPOIS do clique (`setTimeout`), e não no `mousedown`: fechar tira a lista do histórico
+  // com um Voltar, que desfaria o que o mesmo toque acabou de escolher (uma seção, o menu). Na
+  // captura, porque o × da aba de estado para a propagação do clique.
   useEffect(() => {
     if (!aberto) return;
     const fora = (e: MouseEvent) => {
-      if (raiz.current && !raiz.current.contains(e.target as Node)) setAberto(false);
+      if (raiz.current && !raiz.current.contains(e.target as Node))
+        setTimeout(() => setAberto(false));
     };
-    document.addEventListener("mousedown", fora);
-    return () => document.removeEventListener("mousedown", fora);
+    document.addEventListener("click", fora, true);
+    return () => document.removeEventListener("click", fora, true);
   }, [aberto]);
 
   // Com uma opção só não há o que escolher, e um seletor solto lê como controle quebrado.
```

### 5.6 `auli-frontend/src/test/setup.ts`

O histórico do jsdom passa de um teste para o outro, e um `history.back()` pendente cairia no seguinte.

```diff
--- a/auli-frontend/src/test/setup.ts
+++ b/auli-frontend/src/test/setup.ts
@@ -34,7 +34,13 @@ if (typeof window !== "undefined") {
   }
 }
 
-// Unmount React trees between tests so queries don't leak across cases.
-afterEach(() => {
+// Unmount React trees between tests so queries don't leak across cases. The jsdom history outlives
+// the test too, and holds the screen (lib/voltar.ts): clear it, after letting a pending `back()`
+// land here instead of in the next test.
+afterEach(async () => {
   cleanup();
+  if (typeof window === "undefined") return;
+  history.replaceState(null, "");
+  await new Promise((pronto) => setTimeout(pronto));
+  history.replaceState(null, "");
 });
```

### 5.7 `auli-frontend/src/app/App.voltar.test.tsx` (novo)

```tsx
// @vitest-environment jsdom
import { StrictMode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { act, fireEvent, render, screen, within } from "@testing-library/react";
import App from "./App";
import { getEntity } from "../contexto/entities";

vi.mock("axios", () => ({
  default: {
    get: vi.fn(() => new Promise(() => {})),
    post: vi.fn(() => new Promise(() => {})),
    isCancel: vi.fn(() => false),
  },
}));

/** O tempo de uma volta no histórico, que o jsdom faz fora do turno, como o navegador. */
const assentar = () => act(() => new Promise<void>((pronto) => setTimeout(pronto, 5)));
const voltar = async () => {
  history.back();
  await assentar();
};

const faixa = () => within(screen.getByRole("tablist", { name: "Estados abertos" }));
const estado = () => faixa().getByRole("tab", { selected: true }).getAttribute("aria-label");
const irAoEstado = (nome: string) => fireEvent.click(faixa().getByRole("tab", { name: nome }));
const botaoDeFechar = (nome: string) =>
  faixa().getByRole("tab", { name: nome }).querySelector('[title="Fechar (Delete)"]')!;
const fechar = (nome: string) => fireEvent.click(botaoDeFechar(nome));
const escolherNoMapa = (id: string) => {
  const e = getEntity(id)!;
  fireEvent.click(screen.getByRole("button", { name: `Selecionar ${e.name} (${e.state})` }));
};

/** A seção à vista, pelo painel dela na aba de estado ativa. */
const secao = () =>
  document
    .querySelector('[role="tabpanel"]:not([hidden]) [role="tabpanel"]:not([hidden])')
    ?.id.split("-tabpanel-")[1];
const irASecao = (id: string, uf = "rs") =>
  fireEvent.click(document.getElementById(`${uf}-tab-${id}`)!);

const abrirMenu = () => fireEvent.click(screen.getByLabelText("Abrir menu de seções"));
const menuAberto = () => screen.queryByLabelText("Abrir menu de seções") === null;

const tipoDeConsulta = () => screen.getByRole("button", { name: /^Tipo de consulta/ });
const tipoAberto = () => tipoDeConsulta().getAttribute("aria-expanded") === "true";

/** Um toque como o do navegador: `mousedown` e `click` seguidos, com as microtarefas entre eles. */
const tocar = async (el: Element) => {
  fireEvent.mouseDown(el);
  await act(async () => {});
  fireEvent.click(el);
  await assentar();
};

describe("o botão Voltar", () => {
  beforeEach(() => {
    localStorage.clear();
    localStorage.setItem("auli.abas", JSON.stringify({ abas: ["rs"], ativa: "rs" }));
  });

  it("volta pelas seções, na ordem, e o Avançar refaz", async () => {
    render(<App />);
    irASecao("servicos");
    irASecao("faqs");

    await voltar();
    expect(secao()).toBe("servicos");
    await voltar();
    expect(secao()).toBe("chat");

    history.forward();
    await assentar();
    expect(secao()).toBe("servicos");
  });

  it("na primeira tela não segura ninguém: abrir o app não cria entrada", () => {
    const antes = history.length;
    render(<App />);
    expect(history.length).toBe(antes);
  });

  it("volta ao estado anterior, cada um com a sua seção", async () => {
    localStorage.setItem("auli.abas", JSON.stringify({ abas: ["rs", "sp"], ativa: "rs" }));
    render(<App />);
    irASecao("faqs");
    irAoEstado("SEFAZ-SP");
    irASecao("servicos", "sp");

    await voltar();
    expect([estado(), secao()]).toEqual(["SEFAZ-SP", "chat"]);
    await voltar();
    expect([estado(), secao()]).toEqual(["SEFAZ-RS", "faqs"]);
    await voltar();
    expect([estado(), secao()]).toEqual(["SEFAZ-RS", "chat"]);
  });

  it("do primeiro estado escolhido, volta ao mapa", async () => {
    localStorage.clear();
    render(<App />);
    escolherNoMapa("rs");
    expect(estado()).toBe("SEFAZ-RS");

    await voltar();
    expect(estado()).toBe("Novo estado");
    expect(screen.getByRole("group", { name: /Mapa do Brasil/ })).toBeInTheDocument();
  });

  it("passa reto por um estado já fechado", async () => {
    localStorage.setItem("auli.abas", JSON.stringify({ abas: ["rs", "sp", "mg"], ativa: "rs" }));
    render(<App />);
    irAoEstado("SEFAZ-SP");
    irAoEstado("SEF-MG");
    fechar("SEFAZ-SP");

    await voltar();
    await assentar();
    expect(estado()).toBe("SEFAZ-RS");
  });

  it("recarregar a página fica na seção em que ela estava", () => {
    // O navegador guarda o estado da entrada; aqui, o que ele teria guardado.
    history.replaceState({ aba: "rs", "secao.rs": "faqs" }, "");
    render(<App />);
    expect(secao()).toBe("faqs");
  });

  it("um estado fechado e reaberto começa no Chat", async () => {
    render(<App />);
    irASecao("faqs");
    fechar("SEFAZ-RS");
    escolherNoMapa("rs");
    expect(secao()).toBe("chat");
  });

  it("fecha o menu de seções, sem sair da seção", async () => {
    render(<App />);
    irASecao("faqs");
    abrirMenu();

    await voltar();
    expect(menuAberto()).toBe(false);
    expect(secao()).toBe("faqs");

    await voltar();
    expect(secao()).toBe("chat");
  });

  it("da seção escolhida no menu, volta à anterior, e não ao menu", async () => {
    render(<App />);
    irASecao("servicos");
    abrirMenu();
    fireEvent.click(document.getElementById("rs-tabm-faqs")!);
    await assentar();
    expect(secao()).toBe("faqs");

    await voltar();
    expect(secao()).toBe("servicos");
    expect(menuAberto()).toBe(false);
    await voltar(); // o menu não ficou no histórico: cada Voltar muda a tela
    expect(secao()).toBe("chat");
  });

  it("a camada fechada pelo Esc não gasta um Voltar", async () => {
    render(<App />);
    irASecao("faqs");
    abrirMenu();
    fireEvent.keyDown(document, { key: "Escape" });
    await assentar();
    expect(secao()).toBe("faqs");

    await voltar();
    expect(secao()).toBe("chat");
  });

  it("uma camada que abre outra (menu do usuário → código) fecha com um Voltar", async () => {
    render(<App />);
    irASecao("faqs");
    fireEvent.click(screen.getByRole("button", { name: /abrir o menu de ingresso/ }));
    fireEvent.click(screen.getByRole("button", { name: "Criar meu código" }));
    await assentar();
    expect(screen.getByRole("dialog", { name: "Escolha seu código" })).toBeInTheDocument();

    await voltar();
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(secao()).toBe("faqs");
  });

  it("fecha a lista do tipo de consulta, sem sair da tela", async () => {
    render(<App />);
    fireEvent.click(tipoDeConsulta());
    expect(tipoAberto()).toBe(true);

    await voltar();
    expect(tipoAberto()).toBe(false);
    expect(secao()).toBe("chat");
  });

  it("com a lista aberta, um toque fora fecha a lista e vale para o que foi tocado", async () => {
    render(<App />);
    fireEvent.click(tipoDeConsulta());
    await tocar(document.getElementById("rs-tab-faqs")!);
    expect(secao()).toBe("faqs");

    await voltar();
    expect(secao()).toBe("chat");
    fireEvent.click(tipoDeConsulta());
    await tocar(screen.getByLabelText("Abrir menu de seções"));
    expect(menuAberto()).toBe(true);
    expect(tipoAberto()).toBe(false);
  });

  it("com a lista aberta, fechar outro estado pelo × também fecha a lista", async () => {
    localStorage.setItem("auli.abas", JSON.stringify({ abas: ["rs", "sp"], ativa: "rs" }));
    render(<App />);
    fireEvent.click(tipoDeConsulta());
    await tocar(botaoDeFechar("SEFAZ-SP"));
    expect(tipoAberto()).toBe(false);
    expect(estado()).toBe("SEFAZ-RS");
  });

  it("a lista só fecha depois de o clique terminar", async () => {
    // Fechada durante o clique, no Chromium o Voltar dela desfaz o que o clique escolheu. O jsdom não
    // reproduz essa corrida (não roda microtarefas entre os ouvintes); aqui fica a ordem que a evita.
    render(<App />);
    fireEvent.click(tipoDeConsulta());
    fireEvent.click(document.getElementById("rs-tab-chat")!);
    expect(tipoAberto()).toBe(true);
    await assentar();
    expect(tipoAberto()).toBe(false);
  });

  it("no StrictMode, que monta tudo duas vezes, a camada abre e fica aberta", async () => {
    render(
      <StrictMode>
        <App />
      </StrictMode>,
    );
    abrirMenu();
    await assentar();
    expect(menuAberto()).toBe(true);
    await voltar();
    expect(menuAberto()).toBe(false);
    expect(estado()).toBe("SEFAZ-RS");
  });
});
```

### 5.8 `docs/auli_code.md`, §4.2

```diff
--- a/docs/auli_code.md
+++ b/docs/auli_code.md
@@ -769,6 +769,10 @@ A versão exibida e um `__BUILD_ID__` para cache-busting são injetados em build
   põe um spinner na aba enquanto a conversa dela espera resposta e, se a resposta chega com a aba
   escondida, um ponto até ela ser aberta — os dois no lugar do ×, que volta com o mouse sobre a
   aba. Desenho e decisões em [ESTUDO-abas-por-estado.md](ESTUDO-abas-por-estado.md).
+- **Botão Voltar.** [lib/voltar.ts](auli-frontend/src/lib/voltar.ts) põe no histórico do navegador
+  cada troca de seção, de aba de estado e cada camada aberta (a `Sobreposicao` e a lista do tipo de
+  consulta), sem mudar a URL. O Voltar fecha a camada, depois refaz o caminho e só sai do app na
+  primeira tela. Camada nova que não use a `Sobreposicao` chama `useVoltarFecha`.
 - **Registro de entidades (frontend).** [contexto/entities.ts](auli-frontend/src/contexto/entities.ts) é
   **gerado** de `config/registry.toml` por [scripts/tools/gen-frontend-entities.mjs](scripts/tools/gen-frontend-entities.mjs)
   (guardado por `scripts/tools/check-registry-sync.sh`), com **nove** entidades:
```

## 6. Passos

### Passo 1 — Os testes primeiro

Crie a branch `fix/voltar-android`. Aplique só a §5.6 e a §5.7 e rode
`npx vitest run src/app/App.voltar.test.tsx`: 13 dos 16 têm de **falhar**. É o defeito
reproduzido.

### Passo 2 — A correção

Aplique o resto da §5, adaptado ao que a §2 achou. Em `auli-frontend`:

```bash
npm run typecheck && npm run lint && npm run format:check && npm test && npm run build
```

Na base, a suíte fica com 424 testes passando e 6 pulados. São 16 novos.

### Passo 3 — Verificação por mutação

Ponha cada defeito de volta, um por vez, e confirme que o teste cai. Todos caíram na base:

| Defeito posto de volta | Testes que caem |
| --- | --- |
| `pushState` vira `replaceState` (o defeito original) | 11 dos 16 |
| `avancar` nunca substitui a entrada da camada | 1: "da seção escolhida no menu…" |
| A camada fechada fica no histórico | 1: "a camada fechada pelo Esc…" |
| `history.back()` sem o `queueMicrotask` | 3: menu, camada que abre outra, StrictMode |
| Sem a limpeza ao desmontar | 1: "um estado fechado e reaberto…" |
| Sem o `passarReto` | 1: "passa reto por um estado já fechado" |
| Seção inicial fixa em `"chat"` | 1: "recarregar a página…" |
| A camada ignora o Voltar | 4: menu, camada que abre outra, lista, StrictMode |
| A lista do tipo de consulta fora do histórico | 1: "fecha a lista do tipo de consulta…" |
| A lista fecha no `mousedown` | 2: "um toque fora…" e "a lista só fecha…" |
| A lista fecha sem o `setTimeout` | 1: "a lista só fecha depois de o clique terminar" |
| A lista ouve sem a captura | 1: "…fechar outro estado pelo ×…" |

**O jsdom não vê a corrida da D-VOLTAR-7.** Ele não roda microtarefas entre os ouvintes de um mesmo
evento. No Chromium, sem o `setTimeout`, todo toque fora com a lista aberta se perde: o menu não abre,
a seção e o estado não trocam. O teste trava só a ordem; quem mexer ali confere no navegador.

### Passo 4 — Conferência no Android (portão humano)

Pelo IP da rede (`http://192.168…`) o app não abre: o `crypto.randomUUID`, que ele já usa, só existe em
`https` ou `localhost`. Com o celular no cabo e a depuração USB ligada:

```bash
npm run dev -- --host 127.0.0.1
adb reverse tcp:5173 tcp:5173   # no celular, abra http://localhost:5173
```

1. Mapa → SEFAZ-RS → Serviços → FAQs. Voltar quatro vezes: Serviços, Chat, mapa, sai.
2. Abrir o menu de seções e Voltar: fecha o menu, na mesma seção.
3. O mesmo com Minhas perguntas, o log de uma resposta, o ícone do usuário e o tipo de consulta.
4. Com o tipo de consulta aberto, tocar no botão do menu de seções: a lista fecha e o menu abre.
5. RS em FAQs, abrir SP pelo "+", Voltar até o RS: ele está em FAQs, com a conversa intacta.
6. Pelo navegador e pelo ícone na tela inicial, se você usa os dois.

### Passo 5 — Documento, versão e publicação (portão humano)

1. Ponha este documento em `docs/` e mude o **Status** para implementado, com a data e os desvios.
2. `npx markdownlint-cli2 docs/estudo-botao-back-android.md docs/auli_code.md` sem erros.
3. Suba a versão num commit separado: `chore(frontend): v0.1.93`, ou a seguinte, se ela já saiu.
4. Pare e me mostre o resumo. Com a minha confirmação: push, PR, merge e
   `scripts/deploy-frontend.sh`. O servidor não precisa reiniciar.

**Para voltar atrás:** reverta o commit do PR e publique de novo. Nada fica gravado no aparelho.

## 7. Decisão em aberto: Alt+← no computador

Depois de clicar numa seção da barra lateral, o foco fica nela, e a lista trata qualquer seta para a
esquerda como "seção vizinha". Então Alt+←, o Voltar do teclado, troca de seção em vez de voltar. Já é
assim hoje, mas aparece mais agora que o Voltar funciona. A faixa de estados faz o mesmo.

A correção é uma linha no começo de duas funções, `onTabKeyDown` (`Home.tsx`) e `aoTeclar`
(`AbasDeEstado.tsx`); na barra lateral, conferi no Chromium. **Não está no código da §5**, porque o
pedido era o Android. Pergunte-me antes de incluir.

```ts
if (e.altKey) return;
```

## 8. Limites conhecidos

- **Recarregar com uma camada aberta** gasta um Voltar sem efeito visível: a camada não volta, mas a
  entrada dela fica.
- **Fechar o estado que está à vista** também pode gastar um Voltar sem efeito, se o anterior a ele era
  o mesmo que ficou na tela.
- **As setas do teclado** na lista de seções criam uma entrada por seção percorrida.

## 9. O que foi verificado, e o que não

**Verificado** sobre a base, em 28/12/2026: typecheck, lint, formatação, build e a suíte inteira; as
mutações da §6; e o build no Chromium, em tamanho e toque de celular, com o Voltar do próprio
navegador. Antes da correção, o primeiro Voltar saía do Auli; depois, ele segue a §3. Isso cobre o menu
de seções, Minhas perguntas, o código do usuário e o tipo de consulta.

**Não verificado:** um aparelho Android de verdade (é o passo 4), o Auli aberto pelo ícone da tela
inicial, o Voltar com o log de uma resposta aberto (usa a mesma `Sobreposicao`), Safari e Firefox.

## 10. Como ficou (29/12/2026)

A revisão da §2 foi feita sobre o `main` em `f9177f2` (#324). As suposições valiam; só o `abas.ts` tinha
mudado, com o arrasto das abas (`mover`), e o diff da §5.2 entrou deslocado, sem conflito. O resto da §5
entrou como está, com estes acréscimos:

- **O leitor de manual da seção Conectar.** A §3 não o citava, e o Voltar com um manual aberto ia para o
  Chat. Ele entra no histórico pelo `useVoltar`, no campo `manual.<estado>`, e não pelo
  `useVoltarFecha`: como camada, fechar o menu de seções fecharia o manual junto. Recarregar mantém o
  manual aberto. No botão "Voltar aos manuais", a lista é uma tela nova, e o Voltar seguinte reabre o
  manual.
- **O "Recarregar" da tela de erro.** Com a D-VOLTAR-6, uma seção que quebrasse ao montar quebraria de
  novo a cada recarga, sem saída. O botão limpa o `history.state` antes de recarregar, e a pessoa volta
  ao Chat.
- **Alt+← (§7): incluído**, nas duas listas.

São 20 testes novos, e não 16: três no `App.voltar.test.tsx` (o leitor de manual, dois; o Alt+←, um) e
um no `ErrorBoundary.test.tsx`. As 12 mutações da §6 e mais 6, dos acréscimos, derrubam ao menos um
teste cada.

No Chromium, o Voltar usado na conferência foi o do navegador, que pula as entradas criadas sem toque, e
não o `history.back()`: uma entrada criada sem toque é pulada, uma criada depois de um toque não é, como
a D-VOLTAR-1 supõe. **Continuam sem conferência** o Safari e o Firefox.
