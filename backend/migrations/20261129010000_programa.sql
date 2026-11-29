CREATE TABLE programas (
    id BIGSERIAL PRIMARY KEY,
    importado_em TIMESTAMPTZ NOT NULL DEFAULT now(),
    ativo BOOLEAN NOT NULL
);

-- Apenas um Programa ativo por vez.
CREATE UNIQUE INDEX programas_um_ativo ON programas (ativo) WHERE ativo;

-- Catálogo compartilhado entre Programas: o histórico de um Exercício atravessa Programas.
CREATE TABLE exercicios (
    id TEXT PRIMARY KEY,
    nome TEXT NOT NULL,
    video TEXT,
    com_carga BOOLEAN NOT NULL
);

CREATE TABLE semanas (
    id BIGSERIAL PRIMARY KEY,
    programa_id BIGINT NOT NULL REFERENCES programas (id),
    numero SMALLINT NOT NULL CHECK (numero BETWEEN 1 AND 12),
    etapa TEXT NOT NULL CHECK (etapa IN ('base', 'consolidacao', 'alvo')),
    UNIQUE (programa_id, numero)
);

CREATE TABLE treinos (
    id BIGSERIAL PRIMARY KEY,
    semana_id BIGINT NOT NULL REFERENCES semanas (id),
    letra CHAR(1) NOT NULL CHECK (letra IN ('A', 'B', 'C')),
    grupo TEXT NOT NULL,
    UNIQUE (semana_id, letra)
);

CREATE TABLE blocos (
    id BIGSERIAL PRIMARY KEY,
    treino_id BIGINT NOT NULL REFERENCES treinos (id),
    ordem SMALLINT NOT NULL,
    tipo TEXT NOT NULL CHECK (tipo IN (
        'aquecimento', 'meta_de_repeticao', 'bi_set', 'super_set', 'drop_set', 'seis_pesada_doze_leve'
    )),
    intervalo_seg INTEGER NOT NULL CHECK (intervalo_seg >= 0),
    UNIQUE (treino_id, ordem)
);

CREATE TABLE prescricoes (
    id BIGSERIAL PRIMARY KEY,
    bloco_id BIGINT NOT NULL REFERENCES blocos (id),
    ordem SMALLINT NOT NULL,
    exercicio_id TEXT NOT NULL REFERENCES exercicios (id),
    -- Nulos só no Aquecimento (validado no import).
    series SMALLINT CHECK (series >= 1),
    repeticoes TEXT,
    UNIQUE (bloco_id, ordem)
);
