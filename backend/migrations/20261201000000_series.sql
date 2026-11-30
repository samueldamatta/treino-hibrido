-- Série registrada: numero é a posição na Prescrição (1..series). A parte leve só existe em Drop-set e 6 pesada/12 leve.
CREATE TABLE series (
    prescricao_id BIGINT NOT NULL REFERENCES prescricoes (id),
    numero SMALLINT NOT NULL CHECK (numero >= 1),
    kg NUMERIC(6, 2) CHECK (kg >= 0),
    repeticoes SMALLINT CHECK (repeticoes >= 0),
    kg_leve NUMERIC(6, 2) CHECK (kg_leve >= 0),
    repeticoes_leve SMALLINT CHECK (repeticoes_leve >= 0),
    -- Primeiro registro; editar depois não muda qual é a última Série (Carga sugerida).
    registrada_em TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (prescricao_id, numero)
);
