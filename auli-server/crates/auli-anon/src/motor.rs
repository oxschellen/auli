//! O motor do anonimizador: junta o que os reconhecedores acham, resolve as sobreposições, troca
//! cada achado por uma marca numerada (`[CPF_1]`) e sabe desfazer a troca.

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
}

/// O tipo do dado achado. É dele que sai o nome da marca.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntityType {
    Cpf,
    Cnpj,
    Email,
    /// Os demais, pelo nome em `snake_case`: `Custom("razao_social")` vira `[RAZAO_SOCIAL_1]`.
    Custom(String),
}

impl EntityType {
    fn marca(&self) -> String {
        match self {
            Self::Cpf => "CPF".into(),
            Self::Cnpj => "CNPJ".into(),
            Self::Email => "EMAIL".into(),
            Self::Custom(nome) => nome.to_uppercase(),
        }
    }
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

/// Acha tudo o que as `regras` reconhecem em `texto` e põe as marcas. `None` se um achado não cair
/// em fronteira de caractere (defeito de um reconhecedor): o texto não sai pela metade.
pub fn mascarar(regras: &[Box<dyn Recognizer>], texto: &str) -> Option<(String, Mapa)> {
    let achados = sem_sobreposicao(regras.iter().flat_map(|r| r.scan(texto)).collect());
    let mut contagem: HashMap<String, usize> = HashMap::new();
    let mut saida = String::with_capacity(texto.len());
    let mut entries = Vec::with_capacity(achados.len());
    let mut fim = 0;
    for a in achados {
        let nome = a.entity_type.marca();
        let n = contagem.entry(nome.clone()).or_insert(0);
        *n += 1;
        let marca = format!("[{nome}_{n}]");
        saida.push_str(texto.get(fim..a.span.start)?);
        saida.push_str(&marca);
        entries.push(Entrada {
            marca,
            original: texto.get(a.span.start..a.span.end)?.to_string(),
        });
        fim = a.span.end;
    }
    saida.push_str(texto.get(fim..)?);
    Some((saida, Mapa { entries }))
}

/// Entre achados que se sobrepõem, fica o mais longo; no empate, o de maior `confidence`.
fn sem_sobreposicao(mut achados: Vec<PiiEntity>) -> Vec<PiiEntity> {
    achados.sort_by_key(|a| (a.span.start, Reverse(a.span.end)));
    let mut fica: Vec<PiiEntity> = Vec::with_capacity(achados.len());
    for a in achados {
        // Os que ficam estão em ordem e não se sobrepõem: basta olhar o último.
        match fica.last_mut() {
            Some(k) if k.span.sobrepoe(a.span) => {
                let maior = a.span.len() > k.span.len();
                let empate = a.span.len() == k.span.len();
                if maior || (empate && a.confidence > k.confidence) {
                    *k = a;
                }
            }
            _ => fica.push(a),
        }
    }
    fica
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
    fn sobreposicao_fica_o_mais_longo_e_no_empate_o_mais_confiavel() {
        let longo = [("curto", 0, 3, 0.9), ("longo", 1, 5, 0.1)];
        assert_eq!(marcado("abcdef", &longo).as_deref(), Some("a[LONGO_1]f"));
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
