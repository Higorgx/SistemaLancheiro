import { Form, Head } from '@inertiajs/react';
import { isValidElement, type ReactElement } from 'react';

import { QrCode } from '@/components/qr-code';
import { Aviso, Botao, CabecalhoPagina, Campo, FocoNoPrimeiroErro } from '@/components/ui';
import { naPlataforma } from '@/layouts/Plataforma';
import { naRetaguarda } from '@/layouts/Retaguarda';

type Props = { acao: string; plataforma: boolean } & ({ ativo: true } | { ativo: false; segredo: string; uri: string });

export default function Seguranca(props: Props) {
    return (
        <>
            <Head title="Segurança" />
            <CabecalhoPagina titulo="Segurança" />
            {props.plataforma && !props.ativo && (
                <Aviso tom="atencao">
                    <p>O painel da plataforma só abre com o segundo fator ligado. Ative abaixo para continuar.</p>
                </Aviso>
            )}
            <section aria-labelledby="segundo-fator" className="flex max-w-xl flex-col gap-4">
                <h2 id="segundo-fator" className="placa text-secao">
                    Segundo fator no login
                </h2>
                {props.ativo ? (
                    <Aviso tom="sucesso">
                        <p>Ativo. Todo login com a sua conta pede o código do aplicativo autenticador.</p>
                    </Aviso>
                ) : (
                    <>
                        <p>
                            Com o segundo fator, entrar na sua conta pede a senha e um código que muda a cada 30
                            segundos no aplicativo autenticador do celular.
                        </p>
                        <ol className="flex list-decimal flex-col gap-2 pl-5">
                            <li>
                                Abra o aplicativo autenticador e leia este QR Code com a câmera.
                                <QrCode texto={props.uri} rotulo="QR Code para adicionar a conta no aplicativo" />
                            </li>
                            <li>
                                Sem câmera? Escolha adicionar conta com chave e digite:{' '}
                                <code translate="no" className="numeros font-bold break-all select-all">
                                    {props.segredo}
                                </code>
                                . No celular, você também pode{' '}
                                <a href={props.uri} className="font-semibold underline">
                                    abrir no aplicativo
                                </a>
                                .
                            </li>
                            <li>Digite abaixo o código que o aplicativo mostrar.</li>
                        </ol>
                        <Form action={props.acao} method="post" className="flex flex-col gap-4 bg-papel p-5">
                            {({ errors, processing }) => (
                                <>
                                    <FocoNoPrimeiroErro erros={errors} />
                                    <Campo
                                        rotulo="Código do aplicativo"
                                        name="codigo"
                                        inputMode="numeric"
                                        autoComplete="one-time-code"
                                        pattern="[0-9]{6}"
                                        maxLength={6}
                                        spellCheck={false}
                                        required
                                        erro={errors.codigo}
                                    />
                                    <Botao
                                        type="submit"
                                        variante="principal"
                                        className="self-start"
                                        disabled={processing}
                                    >
                                        {processing ? 'Conferindo…' : 'Ativar segundo fator'}
                                    </Botao>
                                </>
                            )}
                        </Form>
                    </>
                )}
            </section>
        </>
    );
}

// O Inertia chama o layout primeiro com as props e depois com a página montada.
Seguranca.layout = (pagina: ReactElement<Props> | Props) => {
    const elemento = isValidElement(pagina) ? pagina : null;
    const plataforma = elemento ? elemento.props.plataforma : (pagina as Props).plataforma;
    return plataforma ? naPlataforma(elemento) : naRetaguarda(elemento);
};
