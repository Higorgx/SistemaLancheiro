#!/usr/bin/env python3
"""Atualiza somente o bloco <script id="dados"> de dashboard/index.html.

Uso: python3 scripts/painel.py < alteracoes.json

Chaves aceitas no JSON de entrada:
  agora, como_testar, testes, trabalho, etapas, fila  -> substituem o valor inteiro
  fases       -> {"<numero>": {campos}}  atualiza a fase pelo número
  requisitos  -> {"RF-01": "feita"}       atualiza o estado do requisito
  decisoes    -> lista de decisões a acrescentar ou substituir pelo id
  registro    -> lista de textos; entram no topo com a data e hora atuais
"""
import json
import re
import sys
from datetime import datetime
from pathlib import Path

PAINEL = Path(__file__).resolve().parent.parent / "dashboard" / "index.html"
BLOCO = re.compile(r'(<script id="dados" type="application/json">)(.*?)(</script>)', re.S)
SUBSTITUIVEIS = {"agora", "como_testar", "testes", "trabalho", "etapas", "fila"}


def aplicar(dados, alteracoes, agora):
    for chave in SUBSTITUIVEIS & alteracoes.keys():
        dados[chave] = alteracoes[chave]

    for numero, campos in alteracoes.get("fases", {}).items():
        fase = next(f for f in dados["fases"] if f["numero"] == int(numero))
        fase.update(campos)

    for rf, estado in alteracoes.get("requisitos", {}).items():
        requisito = next(r for r in dados["requisitos"] if r["id"] == rf)
        requisito["estado"] = estado

    for decisao in alteracoes.get("decisoes", []):
        existentes = [d for d in dados["decisoes"] if d["id"] == decisao["id"]]
        if existentes:
            existentes[0].update(decisao)
        else:
            dados["decisoes"].append(decisao)

    novos = [{"quando": agora.strftime("%d/%m %H:%M"), "o_que": texto} for texto in alteracoes.get("registro", [])]
    dados["registro"] = (novos + dados["registro"])[:30]
    dados["atualizado_em"] = agora.strftime("%d/%m/%Y às %H:%M")
    return dados


def main():
    html = PAINEL.read_text(encoding="utf-8")
    encontrado = BLOCO.search(html)
    if not encontrado:
        sys.exit("bloco script#dados não encontrado")

    dados = aplicar(json.loads(encontrado.group(2)), json.load(sys.stdin), datetime.now())
    texto = "\n" + json.dumps(dados, ensure_ascii=False, indent=2) + "\n"
    PAINEL.write_text(html[: encontrado.start(2)] + texto + html[encontrado.end(2):], encoding="utf-8")


if __name__ == "__main__":
    main()
