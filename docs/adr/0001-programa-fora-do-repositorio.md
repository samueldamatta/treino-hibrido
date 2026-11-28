# Conteúdo do Programa fica fora do repositório

O repositório e a imagem Docker são públicos, mas o Programa é material pago do Time Híbrido (treinos, prescrições, links de vídeo). Por isso o seed do Programa nunca é versionado nem embutido na imagem: ele fica num arquivo ignorado pelo git e é importado no servidor por um comando da CLI do backend. O PDF original também fica fora do repositório, porque contém dados pessoais.

Consequência: um banco novo começa vazio até alguém rodar o import. Testes usam um Programa fictício.
