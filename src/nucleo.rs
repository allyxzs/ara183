//! Núcleo do ARA 183 — Ferramentas Essenciais.
//! Recomenda a ferramenta certa para a tarefa e o material, com EPI,
//! passo a passo seguro e erros comuns de quem está começando.

#[derive(Debug, Clone)]
pub struct Pedido {
    pub tarefa: String,
    pub material: String,
    pub experiencia: String,
}

#[derive(Debug, Clone)]
pub struct Recomendacao {
    pub tarefa: String,
    pub nome: String,
    pub ferramenta: String,
    pub acessorio: String,
    pub alternativas: Vec<String>,
    pub epi: Vec<String>,
    pub tempo_min: u32,
    pub dificuldade: String,
    pub passos: Vec<String>,
    pub erros_comuns: Vec<String>,
    pub dica_material: String,
}

struct TarefaInfo {
    nome: &'static str,
    ferramenta: &'static str,
    acessorio: &'static str,
    alternativas: &'static [&'static str],
    epi: &'static [&'static str],
    tempo_base: u32,
    dificuldade: u32, // 1 fácil .. 3 difícil
    passos: &'static [&'static str],
    erros: &'static [&'static str],
}

fn catalogo(chave: &str) -> Option<TarefaInfo> {
    Some(match chave {
        "pendurar_quadro" => TarefaInfo {
            nome: "Pendurar quadro",
            ferramenta: "Furadeira de impacto (ou parafusadeira com função impacto)",
            acessorio: "broca de vídea 6 mm + bucha S6 + parafuso 4,5×40",
            alternativas: &["gancho adesivo (quadros leves até 2 kg, sem furo)", "prego de aço (madeira/drywall leve)"],
            epi: &["óculos de proteção", "máscara contra poeira"],
            tempo_base: 20, dificuldade: 1,
            passos: &[
                "Marque o ponto com lápis e confira nível: meça a partir do teto ou do rodapé nos dois lados.",
                "Antes de furar, passe um detector de fios/canos ou evite a vertical de tomadas e registros.",
                "Cole fita crepe sobre a marca: a broca não escorrega e a pintura lasca menos.",
                "Fure perpendicular à parede, sem forçar: deixe a broca trabalhar e retire para limpar o pó.",
                "Encaixe a bucha rente à parede (marteladas leves), parafuse deixando 8 mm para fora e pendure.",
            ],
            erros: &[
                "Furar sem verificar fio/cano atrás da parede.",
                "Broca maior que a bucha: o conjunto fica frouxo e o quadro cai.",
                "Apertar o parafuso até o fim e não sobrar onde pendurar.",
            ],
        },
        "furar_parede" => TarefaInfo {
            nome: "Furar parede (prateleira, suporte, cortina)",
            ferramenta: "Furadeira de impacto 650 W+",
            acessorio: "broca de vídea no diâmetro da bucha (6, 8 ou 10 mm)",
            alternativas: &["martelete SDS (concreto duro / muitos furos)"],
            epi: &["óculos de proteção", "máscara contra poeira", "protetor auricular"],
            tempo_base: 30, dificuldade: 2,
            passos: &[
                "Defina bucha e parafuso pela carga: prateleira pesada pede bucha 8 ou 10 mm, nunca 5 mm.",
                "Marque todos os furos, confira nível e prumo antes do primeiro furo.",
                "Fure com impacto em alvenaria/concreto; em azulejo, comece sem impacto até atravessar o esmalte.",
                "Limpe o furo soprando ou com aspirador: pó dentro enfraquece a bucha.",
                "Fixe a peça apertando em cruz, sem espanar a bucha girando no furo.",
            ],
            erros: &[
                "Usar broca de madeira/metal em alvenaria: queima a broca e não fura.",
                "Forçar a furadeira de lado e alargar o furo.",
                "Subestimar a carga e a prateleira arrancar a bucha com o tempo.",
            ],
        },
        "montar_movel" => TarefaInfo {
            nome: "Montar móvel (kit com parafusos)",
            ferramenta: "Parafusadeira a bateria com torque ajustável",
            acessorio: "bit Phillips nº 2 e Allen conforme o kit; torque baixo (4–6)",
            alternativas: &["chave Phillips manual (mais controle em MDF)", "chave Allen do kit"],
            epi: &["luvas de trabalho leves"],
            tempo_base: 60, dificuldade: 1,
            passos: &[
                "Confira todas as peças e ferragens contra o manual antes de começar.",
                "Monte sobre tapete ou papelão para não riscar as chapas.",
                "Aperte só no final: deixe os parafusos frouxos até a estrutura fechar e esquadrejar.",
                "Use torque baixo na parafusadeira: MDF espana fácil e o parafuso gira em falso.",
                "Confira esquadro medindo as diagonais (iguais = esquadrejado) e só então aperte tudo.",
            ],
            erros: &[
                "Apertar tudo no início e a última peça não encaixar.",
                "Torque máximo em MDF/aglomerado: estoura a chapa por dentro.",
                "Pular a conferência de peças e descobrir a falta no fim.",
            ],
        },
        "cortar_madeira" => TarefaInfo {
            nome: "Cortar madeira (tábua, ripa, prateleira)",
            ferramenta: "Serra tico-tico (curvas e cortes retos curtos)",
            acessorio: "lâmina para madeira 10 TPI; guia reta para cortes longos",
            alternativas: &["serrote manual (silencioso, sem tomada)", "serra circular (cortes retos longos, exige prática)"],
            epi: &["óculos de proteção", "máscara contra poeira", "protetor auricular", "luvas (longe da lâmina)"],
            tempo_base: 35, dificuldade: 2,
            passos: &[
                "Meça duas vezes, marque com esquadro e risque a linha inteira do corte.",
                "Prenda a peça com sargento sobre a bancada: mão nunca segura peça solta perto da lâmina.",
                "Desconte a espessura da lâmina (kerf ~2 mm): corte do lado do desperdício da linha.",
                "Avance devagar e deixe a serra cortar; forçar entorta a lâmina e o corte sai torto.",
                "Lixe a borda com lixa 120 e depois 220 no sentido dos veios.",
            ],
            erros: &[
                "Cortar sem prender a peça (vibra, entorta e é perigoso).",
                "Esquecer o kerf e a peça sair 2 mm menor.",
                "Lâmina cega ou errada para o material: queima a madeira e força o motor.",
            ],
        },
        "trocar_torneira" => TarefaInfo {
            nome: "Trocar torneira / reparo de vazamento",
            ferramenta: "Chave inglesa (ajustável) 10\"",
            acessorio: "fita veda-rosca (PTFE), balde e pano; registro geral fechado",
            alternativas: &["chave de grifo (tubos)", "alicate bomba d'água"],
            epi: &["luvas de trabalho", "óculos (respingo e ferrugem)"],
            tempo_base: 40, dificuldade: 2,
            passos: &[
                "Feche o registro do ponto (ou o geral) e abra a torneira para aliviar a pressão.",
                "Coloque balde e pano embaixo: sempre resta água na tubulação.",
                "Solte a porca com a chave inglesa apoiando a peça para não torcer o cano.",
                "Limpe a rosca, aplique fita veda-rosca no sentido do aperto (6–8 voltas).",
                "Aperte com a mão e dê só 1/4 de volta com a chave; abra o registro devagar e confira vazamento.",
            ],
            erros: &[
                "Esquecer de fechar o registro (banho garantido).",
                "Apertar demais e trincar a peça ou espanar a rosca.",
                "Fita veda-rosca no sentido contrário: ela desenrola ao apertar.",
            ],
        },
        _ => return None,
    })
}

pub const TAREFAS: [&str; 5] = [
    "pendurar_quadro",
    "furar_parede",
    "montar_movel",
    "cortar_madeira",
    "trocar_torneira",
];

fn dica_material(material: &str, tarefa: &str) -> Result<String, String> {
    let dica = match (material, tarefa) {
        ("alvenaria", _) => "Alvenaria/tijolo: broca de vídea com impacto; bucha comum S funciona bem.",
        ("concreto", _) => "Concreto: impacto forte ou martelete; fure em etapas e limpe o pó do furo.",
        ("madeira", _) => "Madeira: broca 3 pontas e pré-furo menor que o parafuso para não rachar.",
        ("drywall", _) => "Drywall é oco: use bucha específica para drywall (borboleta/mola), nunca bucha comum.",
        ("metal", _) => "Metal: broca de aço rápido (HSS), rotação baixa e uma gota de óleo de corte.",
        ("plastico", _) => "Plástico: rotação baixa para não derreter; fure com apoio atrás para não trincar.",
        _ => return Err(format!(
            "material desconhecido \"{material}\" (use alvenaria, concreto, madeira, drywall, metal ou plastico)"
        )),
    };
    Ok(dica.to_string())
}

pub fn recomendar(p: &Pedido) -> Result<Recomendacao, String> {
    let info = catalogo(&p.tarefa).ok_or_else(|| {
        format!(
            "tarefa desconhecida \"{}\" (use {})",
            p.tarefa,
            TAREFAS.join(", ")
        )
    })?;
    let dica = dica_material(&p.material, &p.tarefa)?;
    let (fator, extra): (f64, u32) = match p.experiencia.as_str() {
        "iniciante" => (1.4, 1),
        "intermediario" => (1.0, 0),
        "avancado" => (0.75, 0),
        outra => {
            return Err(format!(
                "experiência desconhecida \"{outra}\" (use iniciante, intermediario ou avancado)"
            ))
        }
    };
    let dif = (info.dificuldade + extra).min(3);
    Ok(Recomendacao {
        tarefa: p.tarefa.clone(),
        nome: info.nome.to_string(),
        ferramenta: info.ferramenta.to_string(),
        acessorio: info.acessorio.to_string(),
        alternativas: info.alternativas.iter().map(|s| s.to_string()).collect(),
        epi: info.epi.iter().map(|s| s.to_string()).collect(),
        tempo_min: (info.tempo_base as f64 * fator).round() as u32,
        dificuldade: match dif {
            1 => "fácil".to_string(),
            2 => "média".to_string(),
            _ => "difícil — treine numa peça de sobra antes".to_string(),
        },
        passos: info.passos.iter().map(|s| s.to_string()).collect(),
        erros_comuns: info.erros.iter().map(|s| s.to_string()).collect(),
        dica_material: dica,
    })
}

/// Demo determinística: pendurar quadro em alvenaria, iniciante.
pub fn demo() -> Recomendacao {
    recomendar(&Pedido {
        tarefa: "pendurar_quadro".into(),
        material: "alvenaria".into(),
        experiencia: "iniciante".into(),
    })
    .expect("demo válida")
}

/// Extrai um campo string de um JSON simples (sem crates externas).
pub fn campo_json(json: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{campo}\"");
    let pos = json.find(&chave)? + chave.len();
    let resto = &json[pos..];
    let inicio = resto.find('"')? + 1;
    let fim = resto[inicio..].find('"')? + inicio;
    Some(resto[inicio..fim].to_string())
}

pub fn pedido_de_json(json: &str) -> Result<Pedido, String> {
    Ok(Pedido {
        tarefa: campo_json(json, "tarefa").ok_or("campo \"tarefa\" ausente")?,
        material: campo_json(json, "material").ok_or("campo \"material\" ausente")?,
        experiencia: campo_json(json, "experiencia").ok_or("campo \"experiencia\" ausente")?,
    })
}

fn escapar(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn lista_json(itens: &[String]) -> String {
    let partes: Vec<String> = itens
        .iter()
        .map(|i| format!("\"{}\"", escapar(i)))
        .collect();
    format!("[{}]", partes.join(","))
}

pub fn recomendacao_json(r: &Recomendacao) -> String {
    format!(
        "{{\"tarefa\":\"{}\",\"nome\":\"{}\",\"ferramenta\":\"{}\",\"acessorio\":\"{}\",\"alternativas\":{},\"epi\":{},\"tempo_min\":{},\"dificuldade\":\"{}\",\"passos\":{},\"erros_comuns\":{},\"dica_material\":\"{}\"}}",
        escapar(&r.tarefa), escapar(&r.nome), escapar(&r.ferramenta), escapar(&r.acessorio),
        lista_json(&r.alternativas), lista_json(&r.epi), r.tempo_min, escapar(&r.dificuldade),
        lista_json(&r.passos), lista_json(&r.erros_comuns), escapar(&r.dica_material)
    )
}

pub fn formatar(r: &Recomendacao) -> String {
    let mut s = format!("ARA 183 · Ferramentas Essenciais — {}\n", r.nome);
    s += &format!("ferramenta: {}\nacessório: {}\n", r.ferramenta, r.acessorio);
    s += &format!(
        "tempo estimado: {} min · dificuldade: {}\n",
        r.tempo_min, r.dificuldade
    );
    s += &format!("EPI: {}\n", r.epi.join(", "));
    s += &format!("dica do material: {}\n", r.dica_material);
    s += "alternativas:\n";
    for a in &r.alternativas {
        s += &format!("  - {a}\n");
    }
    s += "passo a passo seguro:\n";
    for (i, p) in r.passos.iter().enumerate() {
        s += &format!("  {}. {p}\n", i + 1);
    }
    s += "erros comuns de iniciante:\n";
    for e in &r.erros_comuns {
        s += &format!("  ! {e}\n");
    }
    s
}

/// Tempos de referência (intermediário) para o gráfico determinístico.
pub fn tempos_referencia() -> Vec<(&'static str, u32)> {
    TAREFAS
        .iter()
        .map(|t| (*t, catalogo(t).map(|i| i.tempo_base).unwrap_or(0)))
        .collect()
}
