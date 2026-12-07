# Exemplo de entrevista

Caso simulado: Marina, dona de uma clínica de fisioterapia, quer "um sistema de agendamento". Trechos escolhidos para mostrar as técnicas de `references/entrevista.md`. As notas entre colchetes explicam o que o agente fez.

---

**Marina:** Quero um sistema pra minha clínica de fisioterapia. Os pacientes marcariam horário sozinhos.

**Agente:** Vamos montar isso em etapas: primeiro eu entendo a ideia, depois organizo em requisitos, escrevo o documento do produto, defino a parte técnica e o plano. Você aprova cada etapa antes de eu seguir. Para começar: como os pacientes marcam hoje, e o que nisso incomoda?

[Explica o processo em duas frases e começa pelo problema, não pelas telas.]

**Marina:** Pelo WhatsApp. A recepcionista responde, olha a agenda de papel e marca. Só que fora do horário ninguém responde, e tem muito paciente que falta sem avisar.

**Agente:** Dois problemas, então: marcação fora do horário e faltas. Me conta a última falta que te incomodou: o que aconteceu?

[Pede caso concreto.]

**Marina:** Semana passada, um paciente de pacote de dez sessões faltou na terceira. Não avisou, o horário ficou vazio, e pelo combinado a sessão conta como feita. Ele reclamou.

**Agente:** Isso traz três coisas que você ainda não tinha mencionado: existem pacotes de sessões, falta sem aviso consome sessão do pacote, e isso gera conflito. O sistema precisa controlar pacotes e saldo de sessões já na primeira versão, ou por enquanto só a agenda?

[Requisito implícito tornado explícito, com pergunta de escopo.]

**Marina:** Nossa, seria ótimo controlar. Mas o principal é a agenda.

[Registro: agenda → primeira versão `[C]`. Pacotes → `[H]` "depois", a confirmar no fechamento, porque "seria ótimo" não é decisão.]

**Agente:** Anotado como desejo; volto a isso no final. Sobre as faltas: até quanto tempo antes o paciente pode cancelar sem perder a sessão?

**Marina:** Não sei... nunca defini direito.

**Agente:** Três formatos comuns, com o efeito de cada um:
1. **24 horas antes.** Simples de explicar; você ainda consegue encaixar outro paciente.
2. **Até o início do dia.** Mais flexível para o paciente; menos chance de reaproveitar o horário.
3. **Sem regra no sistema.** A recepção decide caso a caso; o conflito da semana passada continua possível.

Eu começaria pela primeira, por ser fácil de comunicar e de ajustar depois. Qual faz sentido para você?

[Usuário não sabe: opções concretas com consequência e uma recomendação. A decisão continua dela.]

**Marina:** 24 horas. Mas a recepcionista tem que poder cancelar a qualquer momento.

[Registro: RN "cancelamento pelo paciente só com 24h de antecedência" `[C]`; "recepção cancela a qualquer momento" `[C]`.]

**Agente:** Certo. Quantos fisioterapeutas atendem, e é tudo em um endereço?

**Marina:** Quatro, tudo aqui.

*(mais adiante)*

**Marina:** ...e a Dra. Paula atende às terças na unidade do centro.

**Agente:** Antes você disse que era tudo em um endereço, e agora apareceu a unidade do centro. São dois locais com agendas separadas, ou a unidade do centro é exceção só da Dra. Paula?

[Contradição apontada na hora, sem acusar.]

**Marina:** É uma sala alugada, só ela, só terça. Mas quero abrir uma segunda unidade ano que vem.

**Agente:** Então hoje há dois locais de atendimento, e a tendência é crescer. Vou registrar que cada horário pertence a um local, mesmo sendo quase tudo no mesmo. Custa pouco agora e evita refazer a agenda quando a segunda unidade abrir. Concorda?

[A contradição escondia um requisito de crescimento. Proposta proporcional, confirmada.]

**Marina:** Concordo.

*(mais adiante)*

**Agente:** O paciente vai precisar criar conta com senha para marcar?

**Marina:** Não quero complicar. Põe só nome e telefone.

**Agente:** Dá para fazer. O efeito é este: sem nenhuma verificação, qualquer pessoa que saiba o telefone de um paciente consegue ver e cancelar os horários dele. Um meio-termo é enviar um código por mensagem para o telefone informado, sem senha. Prefere aceitar o risco ou usar o código?

[Decisão arriscada: consequência exposta, alternativa oferecida, escolha dela.]

**Marina:** Código por mensagem. E eu queria lembrete automático no WhatsApp um dia antes.

**Agente:** Anotado. Lembrete por WhatsApp depende de um serviço pago de mensagens e de uma conta comercial sua; os valores e a viabilidade técnica eu confirmo na etapa de arquitetura. Fica como requisito desejado, com essa verificação pendente. Outra coisa: quem decide e aprova as etapas deste projeto é você mesma?

[Não promete o que depende de verificação técnica: `[P]`. Confirma quem aprova os gates.]

**Marina:** Eu e meu sócio, o Renato. Ele cuida do financeiro.

[Registro: aprovadores Marina e Renato. Orçamento → perguntar ao Renato, `[P]`.]

---

## Fechamento apresentado (Gate 1)

> **O produto em um parágrafo.** Um sistema em que os pacientes da clínica marcam, remarcam e cancelam sessões pelo celular a qualquer hora, confirmando a identidade com um código por mensagem. A recepção e os fisioterapeutas veem e administram a agenda de cada local de atendimento. O objetivo é parar de perder marcações fora do horário comercial e reduzir faltas sem aviso.
>
> **Quem usa.** Paciente; recepção; fisioterapeuta; administradora.
>
> **Primeira versão.** Agenda por profissional e local; marcação, remarcação e cancelamento pelo paciente; regra de 24 horas; administração da agenda pela recepção; lembrete um dia antes.
>
> **Depois.** Pacotes e saldo de sessões; pagamentos; segunda unidade com equipe própria.
>
> **Para você confirmar (hipóteses).**
> 1. Pacotes de sessões ficam para depois da primeira versão.
> 2. O paciente escolhe o profissional ao marcar (não é o sistema que distribui).
> 3. Sessões têm duração fixa de 50 minutos.
>
> **Pendências.**
> - Orçamento mensal para infraestrutura e mensagens (Renato).
> - Viabilidade e custo do lembrete por WhatsApp (verificação técnica, etapa de arquitetura).
> - Como dados de saúde dos pacientes serão tratados: o sistema guarda só agenda, ou também evolução clínica? (Marina)
>
> Aprova o Gate 1 com essas pendências, ou prefere resolver alguma antes?
