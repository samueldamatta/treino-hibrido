-- Vídeo trocado no app: o reimport do Programa não sobrescreve.
ALTER TABLE exercicios ADD COLUMN video_editado BOOLEAN NOT NULL DEFAULT false;
