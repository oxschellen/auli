//! `auli-anon` — anonimização de PII das perguntas do Chat da Auli.
//!
//! Substitui identificadores estruturados (CPF, CNPJ, e-mail, …) por placeholders
//! numerados (`[CPF omitido 1]`, `[EMAIL_1]`) **antes** de a pergunta (a) ser gravada no log de
//! pergunta/resposta e (b) sair do processo rumo ao LLM externo. Determinístico,
//! sem rede, in-process.
//!
//! ## Garantias e não-garantias
//! - **O CPF, o CNPJ e a chave de nota fiscal, que traz um CNPJ, não voltam:** a resposta traz a marca,
//!   `[CPF omitido 1]`. Os outros valores voltam, pelo `mapping`. Exceção: o número que a regra não
//!   reconhece (escrito com `%2F`, logo depois de `%20` ou de um algarismo e um ponto), se estiver num
//!   endereço da internet ou num e-mail: o endereço é escondido inteiro, e volta com ele.
//! - O `mapping` devolvido em [`Anonimizado`] contém os **valores originais**: vive apenas
//!   em memória, no escopo da requisição, e **nunca** deve ser serializado em disco.
//! - Falha do sanitizer deve ser tratada pelo chamador como **fail-closed** — descartar o
//!   texto cru e persistir/enviar [`TEXTO_FALLBACK_ERRO`], nunca o original.
//! - O embedding da pergunta continua sendo calculado sobre o **texto original** (é local,
//!   in-process — não há vazamento) para não degradar a busca vetorial.
//! - Nome de pessoa, razão social e endereço são cobertos por **heurística** (Fase 4), com recall
//!   parcial assumido: sem o gatilho/porteiro esperado, a entidade passa. Ver
//!   `docs/auli-anon_pendencias.md`.
//!
//! ## Estado (Fases 0–4)
//! O motor é nosso (`motor.rs`), sem biblioteca de anonimização de terceiros. O CPF, o CNPJ (também o
//! alfanumérico) e a chave de nota ele acha pelo módulo [`documentos`]; o resto, pelos reconhecedores da
//! lista de [`Anonimizador::novo`]:
//! - **Identificador estruturado** (validação por DV ou formato inequívoco): e-mail, telefone, IE,
//!   protocolo, GA, RENAVAM, placa, CEP, data de nascimento, e o endereço da internet que leva um
//!   desses, um CPF, um CNPJ ou uma chave de nota.
//! - **Fase 4, entidade sem forma canônica** (heurística, confiança 0.7): razão social, endereço
//!   e nome de pessoa.
//!
//! ## CPF, CNPJ e chave de nota também nos documentos
//! O módulo [`documentos`] é a regra única dos três, para o chat e para os coletores. Os
//! coletores ainda não o usam.

pub mod documentos;
mod motor;
mod reconhecedores;

use motor::Recognizer;
pub use motor::{Entrada, Mapa};

/// Placeholder gravado no lugar da pergunta quando a anonimização falha. A biblioteca nunca
/// decide sozinha deixar o texto cru passar; o chamador aplica esta política *fail-closed*.
pub const TEXTO_FALLBACK_ERRO: &str = "[ERRO DE ANONIMIZAÇÃO — pergunta descartada do log]";

/// Resultado de [`Anonimizador::anonimizar`].
pub struct Anonimizado {
    /// Texto com a PII substituída por placeholders (`[CPF omitido 1]`, `[EMAIL_1]`, …).
    pub texto: String,
    /// Mapeamento placeholder → valor original, para [`Anonimizador::restaurar`]. Sem o CPF, o CNPJ e a
    /// chave de nota. **Nunca persistir**: contém os valores originais.
    pub mapping: Mapa,
}

/// Erros de anonimização.
#[derive(Debug, thiserror::Error)]
pub enum AnonError {
    /// Um reconhecedor devolveu um trecho que não cai em fronteira de caractere.
    #[error("falha ao anonimizar o texto: trecho fora de fronteira de caractere")]
    Sanitizacao,
}

/// Anonimizador reutilizável. Construir **uma vez** na inicialização do server e compartilhar
/// (os reconhecedores compilam suas regexes no construtor).
pub struct Anonimizador {
    reconhecedores: Vec<Box<dyn Recognizer>>,
}

impl Anonimizador {
    /// Monta a lista de reconhecedores.
    pub fn novo() -> Result<Self, AnonError> {
        Ok(Self {
            reconhecedores: vec![
                Box::new(reconhecedores::EmailRecognizer),
                Box::new(reconhecedores::UrlRecognizer),
                Box::new(reconhecedores::TelefoneBrRecognizer::novo()),
                Box::new(reconhecedores::InscricaoEstadualRecognizer::novo()),
                Box::new(reconhecedores::CepRecognizer::novo()),
                Box::new(reconhecedores::ProtocoloRecognizer::novo()),
                Box::new(reconhecedores::GaRecognizer::novo()),
                Box::new(reconhecedores::RenavamRecognizer::novo()),
                Box::new(reconhecedores::PlacaRecognizer::novo()),
                Box::new(reconhecedores::DataNascimentoRecognizer::novo()),
                Box::new(reconhecedores::RazaoSocialRecognizer::novo()),
                Box::new(reconhecedores::EnderecoRecognizer::novo()),
                Box::new(reconhecedores::NomePessoaRecognizer::novo()),
            ],
        })
    }

    /// Anonimiza `texto`. Determinístico, sem rede, in-process.
    pub fn anonimizar(&self, texto: &str) -> Result<Anonimizado, AnonError> {
        let (texto, mapping) =
            motor::mascarar(&self.reconhecedores, texto).ok_or(AnonError::Sanitizacao)?;
        Ok(Anonimizado { texto, mapping })
    }

    /// Restaura os placeholders de uma resposta do LLM usando o `mapping` da pergunta.
    pub fn restaurar(&self, texto: &str, mapping: &Mapa) -> String {
        mapping.restaurar(texto)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anonimiza(texto: &str) -> Anonimizado {
        let anon = Anonimizador::novo().expect("construir");
        anon.anonimizar(texto).expect("anonimizar")
    }

    /// O mesmo número, escrito de outro jeito, tem a mesma marca; e nenhum deles volta na resposta.
    #[test]
    fn cpf_e_cnpj_saem_com_a_marca_da_pergunta_e_fora_do_mapa() {
        let r = anonimiza(
            "O sócio de CPF 529.982.247-25 (52998224725) e a empresa 11.222.333/0001-81, tel. (51) 99876-5432.",
        );
        assert_eq!(
            r.texto,
            "O sócio de CPF [CPF omitido 1] ([CPF omitido 1]) e a empresa [CNPJ omitido 1], tel. [TELEFONE_1]."
        );
        let guardados: Vec<&str> = r.mapping.entries.iter().map(|e| &e.original[..]).collect();
        assert_eq!(guardados, ["(51) 99876-5432"]);
    }

    /// Mal digitado, sem pontuação ou com letras: na dúvida, o chat esconde.
    #[test]
    fn o_chat_esconde_tambem_o_duvidoso() {
        for (texto, marcado) in [
            ("CPF 529.982.247-26", "CPF [CPF omitido 1]"),
            ("processo 52998224725", "processo [CPF omitido 1]"),
            ("529 982 247 25", "[CPF omitido 1]"),
            ("CNPJ 12.ABC.345/01DE-35", "CNPJ [CNPJ omitido 1]"),
            ("12abc34501de35", "[CNPJ omitido 1]"),
        ] {
            assert_eq!(anonimiza(texto).texto, marcado);
        }
    }

    /// A chave de nota fiscal traz o CNPJ de quem a emitiu: sai inteira, e também não volta.
    #[test]
    fn a_chave_de_nota_sai_com_a_marca_da_pergunta_e_nao_volta() {
        let anon = Anonimizador::novo().expect("construir");
        for (texto, marcado, volta) in [
            (
                "A nota 43260111222333000181550010000012341123456780 (4326 0111 2223 3300 0181 5500 1000 0012 3411 2345 6780) do CNPJ 11.222.333/0001-81, tel. (51) 99876-5432",
                "A nota [CHAVE_NFE omitida 1] ([CHAVE_NFE omitida 1]) do CNPJ [CNPJ omitido 1], tel. [TELEFONE_1]",
                "A nota [CHAVE_NFE omitida 1] ([CHAVE_NFE omitida 1]) do CNPJ [CNPJ omitido 1], tel. (51) 99876-5432",
            ),
            (
                "https://exemplo.test/nfce?p=43260111222333000181550010000012341123456780|2|1|AB",
                "[URL_1]",
                "https://exemplo.test/nfce?p=[CHAVE_NFE omitida 1]|2|1|AB",
            ),
            (
                "Sobre [CHAVE_NFE omitida 2], e a 43-2601-11.222.333/0001-81-55-001-000.001.234-1-12345678-0?",
                "Sobre [CHAVE_NFE omitida 2], e a [CHAVE_NFE omitida 3]?",
                "Sobre [CHAVE_NFE omitida 2], e a [CHAVE_NFE omitida 3]?",
            ),
        ] {
            let r = anon.anonimizar(texto).expect("anonimizar");
            assert_eq!(r.texto, marcado);
            assert_eq!(anon.restaurar(&r.texto, &r.mapping), volta);
        }
    }

    /// As outras regras não levam o CPF, o CNPJ nem a chave, mesmo com a palavra delas antes.
    #[test]
    fn cpf_e_cnpj_vencem_as_outras_regras() {
        for palavra in ["Telefone", "RENAVAM", "Guia", "Protocolo"] {
            for (numero, marca) in [
                ("52998224725", "[CPF omitido 1]"),
                ("11222333000181", "[CNPJ omitido 1]"),
                ("11.222.333/0001-81", "[CNPJ omitido 1]"),
                (
                    "43260111222333000181550010000012341123456780",
                    "[CHAVE_NFE omitida 1]",
                ),
                (
                    "4326 0111 2223 3300 0181 5500 1000 0012 3411 2345 6780",
                    "[CHAVE_NFE omitida 1]",
                ),
            ] {
                let r = anonimiza(&format!("{palavra} {numero}"));
                assert_eq!(r.texto, format!("{palavra} {marca}"));
            }
        }
    }

    /// O número incompleto ou sem conta certa leva o começo do vizinho. O resto do vizinho não pode sair.
    #[test]
    fn a_marca_cobre_o_dado_que_o_numero_so_alcanca_em_parte() {
        for (texto, marcado) in [
            ("CPF 541.993.026 51 2401-3655.", "CPF [CPF omitido 1]."),
            (
                "CNPJ 11.222.333/0001 51 99876-5432.",
                "CNPJ [CNPJ omitido 1].",
            ),
            ("RG 987600053 51 99876-5432.", "RG [CPF omitido 1]."),
            (
                "nascimento e CPF 541993026 25/12/1980.",
                "nascimento e CPF [CPF omitido 1].",
            ),
            (
                "Sem CPF. Rua Bento Lima, 736 90010150.",
                "Sem CPF. [CPF omitido 1].",
            ),
            (
                "Rua dos Andradas 11.222.333/0001-81 ou 11222333000181",
                "[CNPJ omitido 1] ou [CNPJ omitido 1]",
            ),
        ] {
            let r = anonimiza(texto);
            assert_eq!(r.texto, marcado);
            assert!(r.mapping.entries.is_empty(), "volta em {texto:?}");
        }
    }

    /// O CPF encostado não esconde o vizinho das regras dele.
    #[test]
    fn o_dado_encostado_num_cpf_tambem_sai() {
        for (texto, marcado) in [
            (
                "(51) 99876-5432/529.982.247-25",
                "[TELEFONE_1]/[CPF omitido 1]",
            ),
            ("IVW4D21-52998224725", "[PLACA_1]-[CPF omitido 1]"),
        ] {
            assert_eq!(anonimiza(texto).texto, marcado);
        }
    }

    /// Com a palavra dele mais perto que "CPF", o dado é da outra regra, e volta. Sem outra regra que o
    /// reconheça, o número sai como CPF.
    #[test]
    fn o_dado_de_outra_regra_depois_da_palavra_cpf() {
        for (texto, marcado) in [
            ("CPF e telefone 51998765432", "CPF e telefone [TELEFONE_1]"),
            (
                "Sem CPF, o RENAVAM é 12345678901",
                "Sem CPF, o RENAVAM é [RENAVAM_1]",
            ),
            (
                "CNPJ e protocolo 12345678901234",
                "CNPJ e protocolo [PROTOCOLO_1]",
            ),
            (
                "telefone e CPF 51998765432",
                "telefone e CPF [CPF omitido 1]",
            ),
            ("CPF e telefone 52998224726", "CPF e telefone [TELEFONE_1]"),
            ("CPF e celular 52198224726", "CPF e celular [CPF omitido 1]"),
            (
                "Qual CPF vai na guia? CPF 12345678900",
                "Qual CPF vai na guia? CPF [CPF omitido 1]",
            ),
            (
                "Cnpj do processo, cnpj 11222333000182",
                "Cnpj do processo, cnpj [CNPJ omitido 1]",
            ),
        ] {
            let anon = Anonimizador::novo().expect("construir");
            let r = anon.anonimizar(texto).expect("anonimizar");
            assert_eq!(r.texto, marcado);
            let volta = anon.restaurar(&r.texto, &r.mapping);
            assert_eq!(volta == texto, !marcado.contains("omitido"), "{volta}");
        }
    }

    /// A resposta que cita um acórdão: a marca do documento, `[CPF 1]`, não vira o número de quem
    /// perguntou, e a da pergunta também fica. O resto volta.
    #[test]
    fn a_resposta_nao_traz_o_numero_de_volta() {
        let anon = Anonimizador::novo().expect("construir");
        let r = anon
            .anonimizar("Meu CPF é 529.982.247-25 e meu telefone, (51) 99876-5432.")
            .expect("anonimizar");
        let resposta = "O sócio, [CPF 1], foi incluído. Com o seu, [CPF omitido 1], ligamos no ";
        assert_eq!(
            anon.restaurar(&format!("{resposta}[TELEFONE_1]."), &r.mapping),
            format!("{resposta}(51) 99876-5432.")
        );
    }

    /// Quem cola uma resposta anterior traz a marca dela, que não pode passar a valer para outro número.
    #[test]
    fn a_conta_segue_a_da_resposta_colada() {
        let r = anonimiza("Você disse que [CPF omitido 2] é isento. E o 529.982.247-25?");
        assert_eq!(
            r.texto,
            "Você disse que [CPF omitido 2] é isento. E o [CPF omitido 3]?"
        );
        // O modelo costuma escrever o número depois de um espaço estreito, e às vezes um caractere
        // invisível depois do colchete.
        for colada in ["[CNPJ omitido\u{202f}4]", "[\u{200b}CNPJ omitido 4]"] {
            let r = anonimiza(&format!("{colada} ou 11.222.333/0001-81?"));
            assert_eq!(r.texto, format!("{colada} ou [CNPJ omitido 5]?"));
        }
    }

    /// O endereço que o chat devolve com a marca, colado noutra pergunta, continua um endereço só; e a
    /// marca encostada numa palavra não a esconde das outras regras.
    #[test]
    fn a_marca_colada_nao_atrapalha_as_outras_regras() {
        for (texto, marcado) in [
            (
                "Veja https://exemplo.test/x?cpf=[CPF omitido 1]&email=joao%40exemplo.test hoje",
                "Veja [URL_1] hoje",
            ),
            ("[CPF omitido 1]CEP 06015219", "[CPF omitido 1]CEP [CEP_1]"),
        ] {
            assert_eq!(anonimiza(texto).texto, marcado);
        }
    }

    /// O ciclo é **identidade**, não "o valor reaparece em algum lugar".
    ///
    /// A asserção era `contains` até 12/08/2026, e por isso não podia pegar um defeito real: quando
    /// o trecho trocado cobre um caractere que o valor guardado não tem, a restauração devolve o
    /// valor **e come o caractere**. Com `contains`, o texto ainda "contém" o valor e o teste passa;
    /// com igualdade, não passa. Um teste mais fraco que a propriedade que ele guarda é um teste que
    /// mente.
    #[test]
    fn ciclo_restore_recupera_o_original() {
        let anon = Anonimizador::novo().expect("construir");
        let original = "O contribuinte do telefone (51) 99876-5432 pode compensar?";
        let r = anon.anonimizar(original).expect("anonimizar");
        assert_ne!(
            r.texto, original,
            "nada foi mascarado — a fixture perdeu o sentido"
        );
        // O LLM ecoa o placeholder na resposta; o restore devolve o texto EXATO de entrada.
        assert_eq!(
            anon.restaurar(&r.texto, &r.mapping),
            original,
            "o ciclo anonimizar → restaurar não é identidade"
        );
    }

    /// O `cloakrs` tomava uma lista de quantidades por cartão de crédito
    /// (`RELATORIO-ANON-TARF.md` §1). Aqui ela não é dado pessoal: sai como entrou.
    #[test]
    fn lista_de_quantidades_nao_e_marcada() {
        let anon = Anonimizador::novo().expect("construir");
        let original = "Produto: ROST OFF WURTH 300 ML 27101932 6910 12 UN";
        assert_eq!(
            anon.anonimizar(original).expect("anonimizar").texto,
            original
        );
    }

    /// 1 em cada 10 CNPJs corridos também passa na conta do cartão, e com o `cloakrs` saía como
    /// `[CREDIT_CARD_1]`.
    #[test]
    fn cnpj_que_passa_por_cartao_e_cnpj() {
        let anon = Anonimizador::novo().expect("construir");
        let r = anon
            .anonimizar("CNPJ 11222333003520 pode compensar?")
            .expect("anonimizar");
        assert_eq!(r.texto, "CNPJ [CNPJ omitido 1] pode compensar?");
    }

    #[test]
    fn endereco_com_dado_sai_inteiro_e_o_comum_fica() {
        let anon = Anonimizador::novo().expect("construir");
        let r = anon
            .anonimizar(
                "Abri https://exemplo.test/doc_52998224725.pdf em https://exemplo.test/icms.",
            )
            .expect("anonimizar");
        assert_eq!(r.texto, "Abri [URL_1] em https://exemplo.test/icms.");
    }

    /// O endereço, o e-mail e a razão social em que o número está saem inteiros: o que vem depois dele
    /// também é dado pessoal. Na volta, trazem a marca, e não o número.
    #[test]
    fn o_numero_dentro_de_outro_dado_nao_o_parte() {
        let anon = Anonimizador::novo().expect("construir");
        for (dentro, marca, volta) in [
            (
                "https://exemplo.test/x?cpf=529.982.247-25&email=joao%40exemplo.test&tel=5551998765432",
                "[URL_1]",
                "https://exemplo.test/x?cpf=[CPF omitido 1]&email=joao%40exemplo.test&tel=5551998765432",
            ),
            (
                "https://exemplo.test/x?email=joao%40exemplo.test&cnpj=11.222.333/0001-81&nome=FULANO",
                "[URL_1]",
                "https://exemplo.test/x?email=joao%40exemplo.test&cnpj=[CNPJ omitido 1]&nome=FULANO",
            ),
            (
                "joao.52998224725@exemplo.test",
                "[EMAIL_1]",
                "joao.[CPF omitido 1]@exemplo.test",
            ),
            (
                "Comercial Andrade.11222333000181 Ltda",
                "[RAZAO_SOCIAL_1]",
                "Comercial Andrade.[CNPJ omitido 1] Ltda",
            ),
        ] {
            let r = anon
                .anonimizar(&format!("veja {dentro} hoje"))
                .expect("anonimizar");
            assert_eq!(r.texto, format!("veja {marca} hoje"));
            assert_eq!(
                anon.restaurar(&r.texto, &r.mapping),
                format!("veja {volta} hoje")
            );
        }
    }

    #[test]
    fn controle_sem_pii_nao_detecta_nada() {
        let anon = Anonimizador::novo().expect("construir");
        let r = anon
            .anonimizar("Qual o período de inadimplência para cancelar um parcelamento?")
            .expect("anonimizar");
        assert!(
            r.mapping.entries.is_empty(),
            "falso positivo: {:?}",
            r.texto
        );
    }
}
