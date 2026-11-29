-- Execução: o que foi marcado como feito. Semana concluída é derivada, nunca gravada.
CREATE TABLE treinos_concluidos (
    treino_id BIGINT PRIMARY KEY REFERENCES treinos (id),
    concluido_em TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Por Prescrição: o mesmo Exercício pode aparecer em dois Blocos do Treino.
CREATE TABLE exercicios_concluidos (
    prescricao_id BIGINT PRIMARY KEY REFERENCES prescricoes (id)
);
