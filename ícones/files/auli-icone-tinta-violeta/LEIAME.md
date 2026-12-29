# Ícone do Auli — tinta e violeta

**Logotipo:** "A" e pingo do "i" em violeta `#6D3BEF`; "u", "l" e haste do "i" em tinta `#1B1A2E`.
Em fundo escuro, letras `#F1F0F7` e violeta clareado `#8B63F5` (mantém o contraste).
Desenho de 55 × 23, em que uma unidade é 1 px no cabeçalho: maiúscula com 22, minúscula com 15, haste com 4.
As hastes ficam em pixels inteiros, por isso o tamanho certo é 55 × 23 ou um múltiplo inteiro dele.

**Ícone:** o "A" sem a barra, com um ponto no lugar, em branco sobre uma placa violeta `#6D3BEF`.
A palavra inteira não se lê nos 16 px da aba do navegador; uma letra só, sim.

O desenho anterior, de dezembro de 2026, está em [`../auli-icon-tinta-violeta.svg`](../auli-icon-tinta-violeta.svg).

## Arquivos

| Arquivo | Uso |
|---|---|
| `auli-icon.svg` | Ícone mestre, placa violeta de cantos arredondados (favicon SVG, site) |
| `auli-icon-escuro.svg` | Variante para fundos escuros, com a placa em `#8B63F5` |
| `auli-icon-fullbleed.svg` | Quadrado cheio, letra na zona segura (Android, PWA maskable, iOS) |
| `auli-wordmark-fundo-claro.svg` / `-fundo-escuro.svg` | Logotipo sem fundo, para cabeçalho |
| `favicon.ico` | 16, 32 e 48 px |
| `png/auli-icon-{16,32,48,192,512}.png` | Rasters do ícone arredondado |
| `png/auli-icon-escuro-512.png` | Raster da variante escura |
| `png/apple-touch-icon.png` | 180 px, quadrado cheio (o iOS arredonda) |
| `png/auli-icon-maskable-512.png` | PWA `purpose: maskable` |
| `png/auli-icon-1024.png` | Fonte para o gerador de ícones do Tauri |

## Web (`index.html`)

```html
<link rel="icon" href="/favicon.ico" sizes="any">
<link rel="icon" href="/auli-icon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<meta name="theme-color" content="#FFFFFF">
```

## Manifesto PWA

```json
"background_color": "#FFFFFF",
"icons": [
  { "src": "/auli-icon-192.png", "sizes": "192x192", "type": "image/png" },
  { "src": "/auli-icon-512.png", "sizes": "512x512", "type": "image/png" },
  { "src": "/auli-icon-maskable-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable" }
]
```

## Tauri (Android/desktop)

```sh
cargo tauri icon png/auli-icon-1024.png
```
