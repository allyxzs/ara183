use crate::nucleo::tempos_referencia;

/// Gráfico determinístico (byte a byte): tempo de referência por tarefa.
pub fn grafico_svg() -> String {
    let tempos = tempos_referencia();
    let max = tempos.iter().map(|(_, t)| *t).max().unwrap_or(1);
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 820 460\" role=\"img\" aria-label=\"Tempo de referência por tarefa\">\n",
    );
    s += "<rect width=\"820\" height=\"460\" fill=\"#0b0f1a\"/>\n";
    s += "<text x=\"40\" y=\"52\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"700\" fill=\"#f8fafc\">ARA 183 · tempo por tarefa (intermediário)</text>\n";
    for (i, (nome, tempo)) in tempos.iter().enumerate() {
        let y = 96 + i * 66;
        let larg = (*tempo as f64 / max as f64 * 380.0) as u32;
        s += &format!("<text x=\"40\" y=\"{}\" font-family=\"sans-serif\" font-size=\"18\" fill=\"#cbd5e1\">{nome}</text>\n", y + 24);
        s += &format!(
            "<rect x=\"230\" y=\"{y}\" width=\"380\" height=\"34\" rx=\"17\" fill=\"#1e263a\"/>\n"
        );
        s += &format!("<rect x=\"230\" y=\"{y}\" width=\"{larg}\" height=\"34\" rx=\"17\" fill=\"#fb923c\"/>\n");
        s += &format!("<text x=\"628\" y=\"{}\" font-family=\"sans-serif\" font-size=\"21\" font-weight=\"700\" fill=\"#fdba74\">{tempo} min</text>\n", y + 25);
    }
    s += "<text x=\"40\" y=\"438\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#64748b\">estimativa local e determinística · 127.0.0.1:1830</text>\n</svg>\n";
    s
}
