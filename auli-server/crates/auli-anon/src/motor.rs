//! O motor do anonimizador: junta o que os reconhecedores acham, resolve as sobreposições, troca
//! cada achado por uma marca numerada (`[EMAIL_1]`) e sabe desfazer a troca.

use crate::documentos::{Achado, MARCA_DA_PERGUNTA, Marcas, Prova, Tipo, achar};
use regex::Captures;
use std::cmp::Reverse;
use std::collections::HashMap;

/// Trecho do texto, em bytes: `start` entra, `end` não.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    fn len(self) -> usize {
        self.end - self.start
    }

    fn sobrepoe(self, outro: Self) -> bool {
        self.start < outro.end && outro.start < self.end
    }

    fn cobre(self, outro: Self) -> bool {
        self.start <= outro.start && outro.end <= self.end
    }
}

/// O tipo do dado achado. É dele que sai o nome da marca.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntityType {
    /// CPF, CNPJ ou chave de nota, do módulo [`documentos`](crate::documentos), que também escreve a marca dele.
    Numero(Tipo),
    Email,
    /// Os demais, pelo nome em `snake_case`: `Custom("razao_social")` vira `[RAZAO_SOCIAL_1]`.
    Custom(String),
}

/// Um achado. O valor não vem junto: quem precisa dele recorta o texto pelo `span`, e assim a volta
/// devolve sempre o que estava escrito.
#[derive(Debug, Clone, PartialEq)]
pub struct PiiEntity {
    pub entity_type: EntityType,
    pub span: Span,
    /// Só desempata: entre dois achados do mesmo tamanho que se sobrepõem, fica o de valor maior.
    pub confidence: f64,
}

impl From<&Achado> for PiiEntity {
    fn from(a: &Achado) -> Self {
        // Entre "CPF" e o número havia a palavra de outra regra, "CPF e telefone 51998765432": se ela o
        // reconhecer, é dela.
        let de_outra_regra = a.prova == Prova::Rotulo && a.duvidoso;
        Self {
            entity_type: EntityType::Numero(a.tipo),
            span: Span::new(a.ini, a.fim),
            confidence: if de_outra_regra { 0.0 } else { 1.0 },
        }
    }
}

pub trait Recognizer: Send + Sync {
    fn entity_type(&self) -> EntityType;
    fn scan(&self, text: &str) -> Vec<PiiEntity>;
}

/// Uma marca e o que ela esconde.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entrada {
    pub marca: String,
    pub original: String,
}

/// As marcas de um texto, na ordem em que aparecem. **Nunca persistir:** guarda os valores originais.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mapa {
    pub entries: Vec<Entrada>,
}

impl Mapa {
    /// Troca cada marca de `texto` pelo valor original.
    pub fn restaurar(&self, texto: &str) -> String {
        self.entries
            .iter()
            .fold(texto.to_string(), |t, e| t.replace(&e.marca, &e.original))
    }
}

/// Acha os CPF, os CNPJ, as chaves de nota e tudo o que as `regras` reconhecem em `texto`, e põe as
/// marcas. `None` se um achado não cair em fronteira de caractere (defeito de um reconhecedor): o texto não sai pela metade.
///
/// Os três não entram no [`Mapa`], nem dentro de outro valor: o endereço da internet que leva um
/// volta com a marca dele. O mesmo com `+55 51998765032`, um telefone que passa na conta do CPF.
pub fn mascarar(regras: &[Box<dyn Recognizer>], texto: &str) -> Option<(String, Mapa)> {
    let numeros = achar(texto);
    let mut achados: Vec<PiiEntity> = regras.iter().flat_map(|r| r.scan(texto)).collect();
    // As regras leem o texto outra vez, com cada um dos três como uma fila de `_` do mesmo tamanho: em
    // `(51) 99876-5432/529.982.247-25`, os algarismos dele escondem o telefone delas. E também cada marca
    // de uma resposta anterior, colada na pergunta: ela tem espaço, e parte o endereço da internet.
    let fila = |tamanho| "_".repeat(tamanho);
    let mut lido = MARCA_DA_PERGUNTA
        .replace_all(texto, |c: &Captures| fila(c[0].len()))
        .into_owned();
    for n in &numeros {
        lido.replace_range(n.ini..n.fim, &fila(n.fim - n.ini));
    }
    if lido != texto {
        achados.extend(regras.iter().flat_map(|r| r.scan(&lido)));
    }
    achados.extend(numeros.iter().map(PiiEntity::from));
    let mut numeros = numeros.into_iter().peekable();
    let mut marcas = Marcas::da_pergunta(texto);

    let mut contagem: HashMap<String, usize> = HashMap::new();
    let mut saida = String::with_capacity(texto.len());
    let mut entries = Vec::new();
    let mut fim = 0;
    for (a, trecho) in sem_sobreposicao(achados) {
        saida.push_str(texto.get(fim..trecho.start)?);
        fim = trecho.end;
        let nome = match a.entity_type {
            EntityType::Numero(tipo) => {
                while numeros.next_if(|n| n.ini < trecho.end).is_some() {}
                saida.push_str(&marcas.marca(tipo, texto.get(a.span.start..a.span.end)?));
                continue;
            }
            EntityType::Email => "EMAIL".to_string(),
            EntityType::Custom(nome) => nome.to_uppercase(),
        };
        let (mut original, mut de) = (String::new(), trecho.start);
        while let Some(n) = numeros.next_if(|n| n.ini < trecho.end) {
            // Do mesmo tamanho, o número é o próprio valor: a outra regra o tomou do CPF.
            if Span::new(n.ini, n.fim) != a.span {
                original.push_str(texto.get(de..n.ini)?);
                original.push_str(&marcas.marca(n.tipo, &texto[n.ini..n.fim]));
                de = n.fim;
            }
        }
        original.push_str(texto.get(de..trecho.end)?);
        let n = contagem.entry(nome.clone()).or_insert(0);
        *n += 1;
        let marca = format!("[{nome}_{n}]");
        saida.push_str(&marca);
        entries.push(Entrada { marca, original });
    }
    saida.push_str(texto.get(fim..)?);
    Some((saida, Mapa { entries }))
}

/// Junta os achados que se sobrepõem: fica um, com o trecho que todos cobrem, porque o pedaço que só o
/// outro alcança também é dado pessoal.
fn sem_sobreposicao(mut achados: Vec<PiiEntity>) -> Vec<(PiiEntity, Span)> {
    achados.sort_by_key(|a| (a.span.start, Reverse(a.span.end)));
    let mut fica: Vec<(PiiEntity, Span)> = Vec::with_capacity(achados.len());
    for a in achados {
        // Os que ficam estão em ordem e não se sobrepõem: basta olhar o último.
        match fica.last_mut() {
            Some((k, trecho)) if trecho.sobrepoe(a.span) => {
                trecho.end = trecho.end.max(a.span.end);
                if vence(&a, k) {
                    *k = a;
                }
            }
            _ => {
                let trecho = a.span;
                fica.push((a, trecho));
            }
        }
    }
    fica
}

/// Entre dois que se sobrepõem, fica o mais longo; no empate, o de maior `confidence`. Mas o CPF, o
/// CNPJ ou a chave que o outro só cobre em parte fica sempre: o modelo tem de saber que ali havia um.
fn vence(a: &PiiEntity, k: &PiiEntity) -> bool {
    let numero = |e: &PiiEntity| matches!(e.entity_type, EntityType::Numero(_));
    if numero(a) && !k.span.cobre(a.span) {
        return true;
    }
    if numero(k) && !a.span.cobre(k.span) {
        return false;
    }
    let (tamanho, dele) = (a.span.len(), k.span.len());
    tamanho > dele || (tamanho == dele && a.confidence > k.confidence)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reconhecedor de mentira: devolve sempre os mesmos achados.
    struct Fixo(Vec<(&'static str, usize, usize, f64)>);

    impl Recognizer for Fixo {
        fn entity_type(&self) -> EntityType {
            EntityType::Custom("fixo".into())
        }

        fn scan(&self, _: &str) -> Vec<PiiEntity> {
            let achado = |&(tipo, start, end, confidence): &(&str, usize, usize, f64)| PiiEntity {
                entity_type: EntityType::Custom(tipo.into()),
                span: Span::new(start, end),
                confidence,
            };
            self.0.iter().map(achado).collect()
        }
    }

    fn marcado(texto: &str, achados: &[(&'static str, usize, usize, f64)]) -> Option<String> {
        let regras: Vec<Box<dyn Recognizer>> = vec![Box::new(Fixo(achados.to_vec()))];
        mascarar(&regras, texto).map(|(saida, _)| saida)
    }

    #[test]
    fn conta_por_tipo_na_ordem_do_texto() {
        let achados = [("b", 4, 5, 0.5), ("a", 2, 3, 0.5), ("a", 0, 1, 0.5)];
        assert_eq!(
            marcado("x y z.", &achados).as_deref(),
            Some("[A_1] [A_2] [B_1].")
        );
    }

    #[test]
    fn sobreposicao_fica_o_tipo_do_mais_longo_e_a_marca_cobre_os_dois() {
        let longo = [("curto", 0, 3, 0.9), ("longo", 1, 5, 0.1)];
        assert_eq!(marcado("abcdef", &longo).as_deref(), Some("[LONGO_1]f"));
        let no_fim = [("longo", 0, 5, 0.1), ("curto", 3, 6, 0.9)];
        assert_eq!(marcado("abcdefg", &no_fim).as_deref(), Some("[LONGO_1]g"));
        let dentro = [("longo", 0, 5, 0.1), ("curto", 1, 3, 0.9)];
        assert_eq!(marcado("abcdef", &dentro).as_deref(), Some("[LONGO_1]f"));
        // O terceiro é o mais longo de todos, mas é menor do que os dois primeiros juntos.
        let em_fila = [("a", 0, 4, 0.5), ("b", 3, 8, 0.5), ("c", 7, 13, 0.5)];
        assert_eq!(
            marcado("abcdefghijklm.", &em_fila).as_deref(),
            Some("[C_1].")
        );
        for empate in [
            [("fraco", 0, 3, 0.1), ("forte", 0, 3, 0.9)],
            [("forte", 0, 3, 0.9), ("fraco", 0, 3, 0.1)],
        ] {
            assert_eq!(marcado("abcdef", &empate).as_deref(), Some("[FORTE_1]def"));
        }
    }

    #[test]
    fn achados_encostados_ficam_os_dois() {
        let encostados = [("a", 0, 3, 0.5), ("b", 3, 6, 0.5)];
        assert_eq!(
            marcado("abcdef", &encostados).as_deref(),
            Some("[A_1][B_1]")
        );
    }

    /// O achado cobre o espaço, e a volta tem de devolvê-lo: era aí que o `cloakrs` comia um caractere.
    #[test]
    fn a_volta_devolve_o_trecho_inteiro() {
        let regras: Vec<Box<dyn Recognizer>> = vec![Box::new(Fixo(vec![("a", 0, 3, 0.5)]))];
        let (saida, mapa) = mascarar(&regras, "12 UN").expect("trecho em fronteira");
        assert_eq!(saida, "[A_1]UN");
        assert_eq!(mapa.restaurar(&saida), "12 UN");
    }

    #[test]
    fn trecho_fora_de_fronteira_nao_sai_pela_metade() {
        assert_eq!(marcado("ação", &[("a", 0, 2, 0.5)]), None);
    }

    #[test]
    fn restaura_todas_as_repeticoes_e_nao_confunde_1_com_10() {
        let entrada = |n: usize| Entrada {
            marca: format!("[A_{n}]"),
            original: format!("v{n}"),
        };
        let mapa = Mapa {
            entries: (1..=10).map(entrada).collect(),
        };
        assert_eq!(mapa.restaurar("[A_10] [A_1] [A_1]"), "v10 v1 v1");
    }
}
