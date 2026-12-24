# Cloudflare — a configuração da zona `auli.com.br` (auditoria de 23/12/2026)

**Data:** 2026-12-23. **Estado:** auditoria só de leitura, feita pela API com um token de conta e por testes de fora;
quatro mudanças feitas no painel pelo mantenedor no mesmo dia (§2); três pendências pequenas (§3).
**Fora deste documento, de propósito:** o IP do servidor web, os IDs da zona, da conta e do túnel e qualquer dado do
token. O repositório é público, e o IP de origem permitiria contornar o Cloudflare.

## Resumo

- A zona está no plano **Free**, ativa, com os nameservers do Cloudflare (`melnicoff` e `nadia`) delegados no `.br`.
- O achado grave foi uma regra de firewall de 06/07/2025 que devolvia **403 ao Googlebot, ao bingbot e ao
  ChatGPT-User** no site **e na API** — o site estava fora do Google e do Bing. Foi apagada.
- Rocket Loader e Speed Brain foram desligados; o `index.html` no ar voltou a ser, byte a byte, o do `dist/`.
- O `www` passou a redirecionar (301) para `auli.com.br`.
- Faltam o DS do DNSSEC no registro.br, dois registros NS que sobraram e o DMARC (§3).

## 1. Como o tráfego chega

| Endereço | Caminho |
|---|---|
| `auli.com.br` | Cloudflare (proxy) → servidor web (Apache, hospedagem). Estáticos do `dist/`, publicados pelo `scripts/deploy-frontend.sh`. |
| `www.auli.com.br` | Cloudflare → **301** para `https://auli.com.br` (regra de redirect, §2). |
| `api.auli.com.br` | Cloudflare → túnel `auli-api` → `cloudflared` nesta máquina → `http://localhost:3000` (o `auli server`). |

- O túnel é **gerenciado localmente**: a configuração vale pelo `~/.cloudflared/config.yml` (ingress
  `api.auli.com.br` → `http://localhost:3000`; o resto → 404), não pelo painel. O `start_server.sh` sobe o
  `cloudflared tunnel run auli-api` junto com o servidor (log em `/tmp/auli-cloudflared.log`) e o derruba ao sair.
- O servidor escuta só em `127.0.0.1`, então o túnel é a única entrada; ninguém da rede local fala com a `:3000`
  contornando o Cloudflare.
- O **rate limiting é do próprio servidor**, não do Cloudflare: 1 requisição/s por visitante, rajadas de 2
  ([ratelimit.rs](../auli-server/crates/auli-cli/src/api/ratelimit.rs)), com o visitante identificado pelo
  `CF-Connecting-IP`. Um teste local (sem esse cabeçalho) cai todo num balde só e leva 429 rápido.

## 2. O que mudou em 23/12/2026

| Item | Antes | Depois | Por quê |
|---|---|---|---|
| Regra custom "AI Audit - Block AI bots by User Agent" (criada em 06/07/2025 pela página AI Audit) | bloqueava 12 user agents em **todos** os hosts: Applebot, archive.org_bot, bingbot, ChatGPT-User, DuckAssistBot, Googlebot, meta-externalfetcher, MistralAI-User, OAI-SearchBot, Perplexity-User, PerplexityBot, ProRataInc | **apagada** | Google e Bing não indexavam o site (contra o `google-site-verification`, o `sitemap.xml` e o `robots.txt` com `search=yes`); os assistentes "-User" levavam 403 também na API, o que barra o "Conectar sua IA" de quem usa ChatGPT, Mistral ou Perplexity, se o conector se identificar assim. Testado com o user agent de cada um: 403 antes, 200 depois. |
| Rocket Loader | ligado | **desligado** | Reescrevia a tag `<script type="module">` do app e o carregava por um script do Cloudflare: atraso e risco de quebra, sem ganho num app de um bundle só. A 1ª tentativa no painel não salvou; conferir pela API, não pelo botão. |
| Speed Brain (beta) | ligado, com regras vazias (`{}`) | **desligado** | Pré-carrega a próxima página; num app de página única não há próxima página. Só acrescentava um cabeçalho e uma requisição. |
| `www.auli.com.br` | servia uma 2ª cópia do site (200) | **301** para `https://auli.com.br`, mantendo caminho e query | Regra de redirect "www → auli.com.br": `(http.host eq "www.auli.com.br")` → `concat("https://auli.com.br", http.request.uri.path)`, 301, query preservada. `http://www` chega em um salto só. |

O bloqueio de **treino** de IA continua, por dois caminhos que não dependem daquela regra: a configuração gerenciada
de bots (`ai_bots_protection = block`) e o `robots.txt` gerenciado pelo Cloudflare, que acrescenta ao nosso a linha
`Content-Signal: search=yes,ai-train=no,use=reference` e um `Disallow` para cada crawler de treino.

## 3. Pendências

1. **DNSSEC pela metade.** Está "pending" desde 15/12/2026: o Cloudflare gerou as chaves, mas o registro.br não tem o
   DS. Nada quebra, mas também nada está assinado. Para concluir, no painel do registro.br (domínio `auli.com.br`,
   DNSSEC), com os valores de 23/12 — conferir no painel do Cloudflare (DNS → Settings → DNSSEC) antes:
   - **Keytag:** `2371`; **algoritmo:** 13; **tipo de digest:** 2 (SHA-256)
   - **Digest:** `894CB83CAB37565BB36859DDFE05A5044AFE6A61EC6B28369747311C01582918`

   O Cloudflare passa a "active" sozinho. **Cuidado para sempre:** antes de desligar o DNSSEC ou tirar o domínio do
   Cloudflare, remover o DS no registro.br — na ordem inversa, o domínio para de resolver.
2. **Dois NS sobrando.** A zona tem registros NS de `auli.com.br` para `a.auto.dns.br` e `b.auto.dns.br`, restos do
   DNS do registro.br de antes da mudança. A delegação real é para o Cloudflare, então não fazem nada: apagar em
   DNS → Records.
3. **Sem DMARC.** O domínio já declara que não manda nem recebe e-mail (MX nulo `.` e `v=spf1 -all`); falta o
   `_dmarc` para fechar a falsificação: TXT, nome `_dmarc`, conteúdo `v=DMARC1; p=reject;`.

**Opcionais, sem urgência:**

- **Cache.** Os `.json` e `.md` de dados não são guardados pelo Cloudflare (`cf-cache-status: DYNAMIC`): cada visita
  baixa do servidor web (o índice de acórdãos do RS tem 8 MB, 1,7 MB com Brotli). Uma Cache Rule para eles é segura,
  porque o app pede cada um com o `?v=<build>` e cada deploy muda a chave. Os `/assets/*` já são cacheados, mas o
  navegador os guarda só 2 h (`browser_cache_ttl = 7200`); com nomes com hash, poderiam ficar um ano. Só vale se o
  tráfego crescer. O Smart Tiered Cache (grátis) também está desligado.
- **HTTP/3** está desligado desde 09/09/2026 — foi desligado de propósito, então fica como está.

## 4. O que está certo

- **TLS:** modo **Full (strict)** — criptografia até o servidor web, com o certificado dele verificado. Universal
  SSL da Google Trust Services válido até 11/02/2027, com reserva da Let's Encrypt, renovação automática. TLS mínimo
  1.2 (1.0 e 1.1 recusados), TLS 1.3 com 0-RTT, troca de chaves pós-quântica, Always Use HTTPS e Automatic HTTPS
  Rewrites ligados.
- **HSTS:** vem do Apache (um ano, com subdomínios), não do Cloudflare, cujo HSTS está desligado. O
  `api.auli.com.br` não manda HSTS próprio, mas fica coberto pelo `includeSubDomains` do domínio.
- **Compressão:** Brotli ligado; Early Hints ligado. Minify desligado (recurso descontinuado pelo Cloudflare).
- **Segurança:** nível medium, Browser Integrity Check ligado, DDoS gerenciado. Nenhuma regra custom, regra de IP,
  lockdown, regra de user agent ou rate limiting de borda. A proteção gerenciada está ativa: uma requisição com o
  padrão do Log4j no user agent leva 403.
- **Bots:** Bot Fight Mode desligado (ele desafiaria clientes legítimos da API); treino de IA bloqueado (§2).
- **DNS (8 registros):** `auli.com.br` A e `www` CNAME com proxy; `api` CNAME para o túnel, com proxy; MX nulo; os
  dois NS sobrando (§3); TXT de verificação do Google Search Console; TXT do SPF.
- **Page Rules:** nenhuma (0 de 3, visto no painel).
- **Túnel `auli-api`:** saudável, 4 conexões em São Paulo (GRU), `cloudflared` 2026.12.2 com atualização automática
  diária, troca de chaves pós-quântica, nenhum erro no log desde a subida.

## 5. Como refazer esta auditoria

- **Token:** um token **de conta**, só leitura, salvo em `~/.config/cloudflare/read-only-audit.token`
  (permissão 600, expira em 24/03/2027). Permissões de leitura: Zone (Zone Settings, DNS, SSL and Certificates, Cache
  Rules, Page Rules, Zone WAF, Firewall Services, Transform Rules, Dynamic Redirect, Config Rules, Bot Management) e
  Account (Cloudflare Tunnel). Passá-lo ao `curl` por descritor (`-H @<(printf 'Authorization: Bearer %s\n' ...)`),
  fora da linha de comando, e nunca imprimi-lo. Só `GET`.
- **Pegadinhas da API:**
  - `GET /user/tokens/verify` responde "Invalid API Token" para token de conta; o certo é
    `GET /accounts/{conta}/tokens/verify`.
  - Page Rules não aceitam token de conta ("does not support account owned tokens"): ver no painel.
  - "could not find entrypoint ruleset in the … phase" quer dizer que a fase não tem regra nenhuma, não erro.
  - O Speed Brain não aparece em `GET /zones/{zona}/settings`; ler em `/settings/speed_brain`.
- **Leituras:** `/zones?name=auli.com.br`; `/zones/{zona}/settings`; `/dns_records`; `/rulesets` e
  `/rulesets/phases/{fase}/entrypoint` para `http_request_firewall_custom`, `http_request_dynamic_redirect`,
  `http_request_cache_settings`, `http_ratelimit`, `http_request_transform`, `http_response_headers_transform` e
  `http_config_settings`; `/dnssec`; `/bot_management`; `/ssl/certificate_packs`;
  `/accounts/{conta}/cfd_tunnel?is_deleted=false`.
- **Testes de fora:**
  - bloqueio por user agent: `curl -A "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)"`
    (e bingbot, ChatGPT-User) no site e em `/v1/health` da API — esperado 200;
  - página intacta: o `index.html` no ar igual, byte a byte, ao `auli-frontend/dist/index.html` do último deploy;
  - redirect: `https://www.auli.com.br/x?y=1` → 301 para `https://auli.com.br/x?y=1`;
  - DS no `.br`: `dig DS auli.com.br @a.dns.br` (nesta máquina o `dig +short` aborta; usar o `dig` sem ele).
