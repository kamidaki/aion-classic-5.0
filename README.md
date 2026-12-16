# Aion Classic 5.0 — Lost Academy Group

<div align="center">

<img src="Ferramentas%20e%20Documentos/Banner/logo-512x512.png" alt="Aion Classic 5.0" width="180" height="180" />

</div>

<p align="center">
  <img src="https://img.shields.io/badge/Aion_Classic-5.0_EU-0ea5e9?style=for-the-badge" alt="Aion Classic 5.0" />
  <img src="https://img.shields.io/badge/Java-25_LTS-f97316?style=for-the-badge&logo=openjdk&logoColor=white" alt="Java 25 LTS" />
  <img src="https://img.shields.io/badge/Idioma_Padr%C3%A3o-Portugu%C3%AAs_(PT--BR)-10b981?style=for-the-badge" alt="Português Padrão" />
  <img src="https://img.shields.io/badge/Refer%C3%AAncia-GameForge_GSID_1-3b82f6?style=for-the-badge" alt="GameForge GSID 1" />
</p>

Emulador independente de **Aion Classic 5.0**, mantido em código aberto pela equipe **Lost Academy Group** para pesquisa, preservação técnica e reprodução fiel da versão oficial europeia publicada pela Gameforge.

> [!NOTE]
> Este repositório adota **Português (PT-BR)** como idioma padrão de desenvolvimento e documentação. Consulte [`CONTRIBUTING.md`](./CONTRIBUTING.md), [`SUPPORT.md`](./SUPPORT.md) e [`CONTEXT.md`](./CONTEXT.md) antes de utilizar ou contribuir.

---

## Estado Atual do Desenvolvimento

Os indicadores abaixo refletem o estágio atual conhecido do emulador em relação aos seus principais blocos funcionais:

| Frente de Desenvolvimento | Progresso Atual | Observações |
| :--- | :---: | :--- |
| **PvE** | **95% concluído** | Mapas, missões, sistemas, npcs, habilidades, objetivos, aion look, siel envil, auction house, wardrobe, daeva pass, Siege e todos demais. |
| **Full PvP** | **100% concluído** | Mecânicas e fluxos PvP operacionais dentro da arquitetura do servidor. |
| **Classe Bard** | **99.3% concluído** | A classe está completamente implementada e funcional, faltando apenas a checagem em PvP real. |

> [!WARNING]
> Esses percentuais representam **indicadores gerais do estado atual do projeto** e **não constituem garantia** de que todas as funcionalidades individuais estejam livres de bugs ou divergências.


**Imagens do jogo em execução pelo emulador:**


<p align="center">
  <img src="https://github.com/user-attachments/assets/17be89b1-0cbe-4f20-840b-b765b522f3c9" width="49%" />
  <img src="https://github.com/user-attachments/assets/c05a49d7-052e-478f-b140-2fea698a9ac1" width="49%" />
</p>

<p align="center">
  <img src="https://github.com/user-attachments/assets/e25ff55b-37f0-4b07-bce7-1d73c431a2d7" width="49%" />
  <img src="https://github.com/user-attachments/assets/101a6157-17c4-496b-9ce2-0a6d721ff0ae" width="49%" />
</p>

<p align="center">
  <img src="https://github.com/user-attachments/assets/33f79ad0-62a5-43f6-9e73-6b42f9c5538e" width="49%" />
  <img src="https://github.com/user-attachments/assets/027e7779-5a44-4e9c-9563-34994f51a38c" width="49%" />
</p>

<p align="center">
  <img src="https://github.com/user-attachments/assets/7cd5d746-b083-463c-8874-7f475065fd16" width="49%" />
  <img src="https://github.com/user-attachments/assets/3abd1cd7-3eaa-4b89-8a52-0da6f210821f" width="49%" />
</p>

<p align="center">
  <img src="https://github.com/user-attachments/assets/686ba66c-54a8-43d2-a3c3-2284153a60c9" width="49%" />
  <img src="https://github.com/user-attachments/assets/4b859cac-d4db-4f65-b46c-5aaf6010b188" width="49%" />
</p>

---

## Objetivo Principal

O objetivo principal deste projeto é alcançar **100% de fidelidade PvE ao Aion Classic 5.0 Oficial EU, publicado pela Gameforge**.

O único servidor de referência adotado para o desenvolvimento Open Source é exclusivamente:

**GameServer 1 — GameForge (`GSID 1`)** (`Código Fonte - Emulador/game-server-gameforge`).

Toda implementação deve ser **idêntica à referência oficial Gameforge**, sendo aceita alteração superior apenas quando se tratar de correção de bug comprovadamente existente no servidor oficial.

---

## Estrutura do Projeto e Módulos

```text
.
├── .github/                              # Templates de Issues/PRs, CODEOWNERS e pipelines CI
├── Código Fonte - Emulador/              # Projeto Maven Java 25 LTS
│   ├── commons/                          # Núcleo NIO, pools HikariCP, criptografia, GeoIP e utilitários
│   ├── login-server/                     # Servidor de autenticação (porta 2106) e gestão de contas
│   ├── chat-server/                      # Servidor de chat em tempo real (porta 10241)
│   ├── game-server-gameforge/            # GameServer 1 (GameForge GSID 1 | porta 7777) — ATIVO POR PADRÃO
│   ├── game-server-remake/               # Módulo auxiliar isolado (DESABILITADO por padrão no Open Source)
│   └── game-server-battleroyale/         # Módulo auxiliar isolado em perfil opcional (DESABILITADO por padrão)
├── Emulador - Produto Final/             # Distribuição pronta com configs locais de exemplo e libs sincronizadas
├── Ferramentas e Documentos/
│   ├── Auditorias e Relatórios/              # Relatórios e matrizes técnicas de auditoria
│   ├── Blender - Plugins/                    # Plugins de mapas e modelos 3D para Blender (pastas e .zip)
│   ├── Códigos bin64/                        # Módulos nativos C/C++ (incluindo version.dll e estudos RTTI)
│   ├── Geo and Nav Builder - Official Client/# Gerador nativo Java de Geodata (.geo/.mesh/.png) e Navegação BANV v2 (.nav) sem Blender
│   ├── Opcodes Oficiais - Classic 5.0/        # Referências de opcodes do cliente oficial 5.0
│   ├── Patch final - Client 5.0/             # Patch do cliente e guia de versões em README.md
│   └── docs/                                 # Relatórios de auditoria, PRs, vulnerabilidades e validação final
```

Por padrão de distribuição e inicialização (`Emulador - Produto Final/Config/config-example.json`), **apenas o GameServer GameForge (`GSID 1`)** permanece habilitado em conjunto com `ChatServer` e `LoginServer`.

---

## Requisitos, Configuração de Banco de Dados e Compilação

### Pré-requisitos
- **Java Development Kit (JDK) 25 LTS** (compilação configurada com `<maven.compiler.release>25</maven.compiler.release>`).
- **Apache Maven 3.9+**.
- **MySQL 8.x** ou **MariaDB 10.x** em execução local ou na rede configurada.

### Arquitetura de Configuração do Banco de Dados e Fallback Automático

Todos os servidores Java (`ChatServer`, `LoginServer`, `GameServer-GameForge`, `GameServer-Remake` e `GameServer-BattleRoyale`) e o launcher desktop em Rust (`Aion Classic - EMULADOR.exe`) utilizam uma estratégia unificada com **duas fontes de configuração**, sempre respeitando rigorosamente esta ordem de prioridade:

1. **Primeira tentativa (fonte primária):** `config/network/database.properties` de cada servidor.
   - Os arquivos `database.properties` distribuídos no repositório permanecem versionados exclusivamente com credenciais genéricas de referência (`127.0.0.1:3306`, usuário `LostAcademyGroup`, senha `LostAcademyGroup`, preservando o schema de cada servidor: `aionclassic_cs`, `aionclassic_ls`, `aionclassic_gs`, `aionclassic_gs2`, `aionclassic_gs3`).
2. **Segunda tentativa (fallback automático):** `Emulador - Produto Final/Config/config.json`.
   - Arquivo estritamente **local e privado** (ignorado pelo `.gitignore`, jamais versionado no GitHub).
   - Acionado automaticamente durante a inicialização do pool HikariCP (`DatabaseFactory`) sempre que `database.properties` estiver ausente, vazio, incompleto ou falhar na conexão/autenticação com o MySQL.
   - As credenciais da fonte de fallback são utilizadas integralmente e de forma isolada, sem jamais misturar usuário de uma fonte com senha de outra e sem manter dois pools simultâneos.

### Instalação e Configuração das Credenciais Locais (Obrigatório)

Antes de iniciar o emulador com suas próprias credenciais MySQL:

1. Acesse a pasta:
   ```text
   Emulador - Produto Final/Config/
   ```
2. Renomeie (ou copie, mantendo `config-example.json` intacto para futuras atualizações do repositório) o arquivo:
   ```text
   config-example.json  --->  config.json
   ```
3. Abra `Emulador - Produto Final/Config/config.json` e configure suas credenciais MySQL (`url`, `host`, `port`, `user`, `password`) nos blocos `database` e `databases`.
4. **Nunca publique ou adicione `Config/config.json` ao controle de versão.** O arquivo já está protegido pelo `.gitignore` raiz, enquanto `config-example.json` permanece intacto como modelo público.

> [!IMPORTANT]
> As credenciais genéricas presentes em `database.properties` e `config-example.json` (`127.0.0.1:3306`, usuário `LostAcademyGroup`, senha `LostAcademyGroup`) destinam-se **unicamente a ambiente local de exemplo e desenvolvimento** — nunca utilize credenciais padrão em ambientes expostos em rede ou produção.

### Como Iniciar os Servidores e Comportamento do Launcher Rust

- **Via Launcher Desktop (`Emulador - Produto Final/Aion Classic - EMULADOR.exe`):**
  - O executável Rust lê `Config/config.json` automaticamente com inicialização assíncrona de alta performance (sem bloqueio de abertura por MySQL ou varredura síncrona de processos) e perfil persistente do WebView2. Caso `Config/config.json` ainda não exista, carrega `Config/config-example.json` apenas em modo leitura (sem criar ou sobrescrever arquivos `database.properties`) e exibe aviso orientando a renomeação para `config.json`.
  - O controle de quais GameServers permanecem ativos é feito **exclusivamente** pela propriedade `"enabled": true` / `false` no bloco `servers` de `Config/config.json` (editável diretamente no arquivo ou pela aba **Arquitetura & Portas** do painel, com recarregamento em tempo real). Ao habilitar 1, 2 ou mais GameServers, o orquestrador prepara automaticamente os bancos/migrations e registra os respectivos GSIDs no `LoginServer`, sem nenhuma etapa manual adicional.
  - Na verificação de banco e na orquestração prévia de schemas/migrations, o launcher aplica exatamente a mesma prioridade dos servidores Java (`database.properties` -> fallback `Config/config.json`).
  - A ordem de inicialização automática é: `ChatServer` (`10241`) -> `LoginServer` (`2106`) -> GameServers habilitados em ordem de GSID (padrão Open Source: `GameServer-GameForge` na porta `7777`).
- **Via Linha de Comando (Individual):**
  - Execute cada servidor a partir do respectivo diretório em `Emulador - Produto Final/<Servidor>` utilizando o runtime em `../Config/java-deployment/bin/java.exe` e classpath `./libs/*`. Cada instância resolve automaticamente `../Config/config.json` caso a tentativa primária em `database.properties` falhe.

### Diagnóstico de Falhas de Conexão

- Os logs de inicialização dos servidores Java e do launcher Rust informam explicitamente qual fonte conectou (`database.properties` ou `Config/config.json`) e o alvo JDBC sanitizado, **nunca exibindo senhas ou tokens**.
- Caso ambas as tentativas falhem, o sistema registra uma mensagem unificada de erro identificando separadamente a causa da **Tentativa 1 (`database.properties`)** e da **Tentativa 2 (`Config/config.json`)** (incluindo orientação caso `Config/config.json` ainda não tenha sido criado a partir de `config-example.json`).

### Compilação Maven
Defina `JAVA_HOME` apontando para o JDK 25 antes de executar o Maven:

```bash
mvn clean package --file "Código Fonte - Emulador/pom.xml"
```

Os artefatos principais gerados seguem a padronização `LostAcademyGroup`:
- `commons-LostAcademyGroup.jar`
- `login-server-LostAcademyGroup.jar`
- `chat-server-LostAcademyGroup.jar`
- `game-server-LostAcademyGroup.jar`

### Módulos OBRIGATÓRIOS para que o Cliente oficial funcione:
- A conexão do cliente ao emulador é feita de forma autônoma pela proxy `version.dll` localizada em [`Ferramentas e Documentos/Códigos bin64/Código Fonte - Version.dll/`](./Ferramentas%20e%20Documentos/C%C3%B3digos%20bin64/C%C3%B3digo%20Fonte%20-%20Version.dll/README.md).
- O pacote do Patch Client 5.0 e seu histórico de versões estão documentados em [`Ferramentas e Documentos/Patch final - Client 5.0/README.md`](./Ferramentas%20e%20Documentos/Patch%20final%20-%20Client%205.0/README.md).

Observação: Baixe o cliente oficial pelo site [https://gameforge.com/en-GB/play/aion_classic](https://gameforge.com/en-GB/play/aion_classic), depois acesse o Link do Patch acima e baixe-o também, depois COPIE TODAS PASTAS E ARQUIVOS PRA DENTRO DO CLIENT OFICIAL e SUBSTITUA.

Ainda está com problema ? Tente solicitar ajuda para algum modelo de IA (Por exemplo: Gemini, GPT ou Claude)

---

## Política de Pull Requests

**Somente serão aceitos Pull Requests que contribuam diretamente para o objetivo principal do projeto.**

Toda contribuição deve ser direcionada exclusivamente ao **GameServer 1 — GameForge (`GSID 1`)**, aos serviços compartilhados indispensáveis para sua operação (`commons`, `login-server`, `chat-server`, `version.dll`) ou à implementação de suporte multilíngue.

### Contribuições que NÃO serão aceitas
Pull Requests serão recusados caso:
- Alterem o escopo para outros GameServers;
- Introduzam ou mencionem referências ao **GSID 2**;
- Introduzam ou mencionem referências ao **GSID 3**;
- Modifiquem o comportamento de servidores secundários;
- Desviem da compatibilidade com o **GameForge GSID 1**;
- Alterem o idioma padrão do projeto para inglês;
- Introduzam funcionalidades incompatíveis com a proposta do projeto ou dependam de caminhos locais/credenciais privadas.

### Regra de Idioma e Multilínguas
- O projeto continuará sendo desenvolvido e documentado em **Português (PT-BR)**.
- **Única exceção referente a idioma:** serão aceitas contribuições relacionadas à implementação ou melhoria de um **sistema multilínguas**, permitindo ao usuário final escolher o idioma desejado sem alterar o idioma padrão existente.

Para detalhes completos sobre evidências exigidas, padrão de commits e critérios de revisão, leia [`CONTRIBUTING.md`](./CONTRIBUTING.md).

---

## Suporte e Governança

Este projeto é distribuído no modelo **AS-IS (como está)**, conforme os termos em [`LICENSE`](./LICENSE) e [`SUPPORT.md`](./SUPPORT.md). **Não há prestação de suporte técnico individual** para instalação, configuração de MySQL, obtenção de cliente ou ajustes personalizados.

Consulte também:
- [`CONTEXT.md`](./CONTEXT.md) — arquitetura técnica e fluxos principais;
- [`SECURITY.md`](./SECURITY.md) — modelo de segurança e divulgação responsável;
- [`CODE_OF_CONDUCT.md`](./CODE_OF_CONDUCT.md) — código de conduta da comunidade.

---

## Website Aion Remake

**Website:** [https://aionlostacademy.com/](https://aionlostacademy.com/)

O **Aion Remake** é um projeto independente em desenvolvimento pela equipe **Lost Academy Group**.

Ele representa a junção de **Aion Retail** com **Aion Classic 5.0**, tendo recebido modificações e reestruturações para se tornar uma nova experiência de jogo, que será disponibilizada futuramente para que a comunidade possa conhecer e jogar.

> [!NOTE]
> O **Aion Remake é um projeto separado** deste repositório Open Source (**Aion Classic 5.0 — Lost Academy Group**). Pull Requests neste repositório devem permanecer exclusivamente alinhados ao objetivo oficial PvE do **GameServer 1 (GameForge GSID 1)**.

---


## Origem e Créditos

**POC Variant:** [https://github.com/acottis/aion](https://github.com/acottis/aion)
**Beyond Aion:** [https://github.com/beyond-aion/aion-server](https://github.com/beyond-aion/aion-server)

Este emulador possui origem técnica direta no código **PoC Variant** com integração da base **Beyond Aion Emulator**, conforme o fluxo de evolução abaixo:

```text
Nascimento da primeira versão 3.0, "PoC Rust Emulator".
↓
Atualização e adaptação para o primeiro emulador em Rust funcional 4.5
↓
Emulador estável em Rust na 4.5 EU GameForge, parcialmente jogável.
↓
Atualização do Emulador em Rust para versão 5.0 EU GameForge, parcialmente jogável.
↓
Estabilização de OPCODES e OFFSETS, marcando emulador Rust totalmente compatível com o CLIENT 5.0 Oficial
↓ 
Portabilidade completa do emulador RUST 5.0 para dentro do JAVA Retail 4.8 da Beyond Aion
↓
Reestruturação da arquitetura de Chat e Login para corresponder ao funcionamento do Classic
↓
Correção Pacote por Pacote em todos Servidores, garantindo pareamento 1:1 entre jogo e servidor.
↓
Integração de todas funcionalidades e serviços do Classic 5.0
↓
Aion Classic 5.0 — Lost Academy Group (Java 25 LTS)
↓
[PENDENTE] -> Conversão para Release atualizada de Rust, eliminando 100% de códigos Java, tornando-o novamente emulador 100% em Rust para sua versão finalizada do desenvolvimento. 
```

O projeto nasceu a partir da POC escrita em Rust, foi onde nós adaptamos e corrigimos para ficar compatível inicialmente com a versão 4.5 Classic, conseguimos desenvolver toda base inicial de login, criação de personagens, entrar no jogo e conseguir executar funções básicas, em sequência a GameForge atualizou para 5.0, foi quando nós também atualizamos nosso emulador Rust para 5.0, realizamos toda adaptação necessária de protocolos, roteamento e funcionalidades, depois nós baixamos o emulador base Retail 4.8 da Beyond Aion e portamos o emulador Rust para dentro dele, realizando modificações profundas principalmente no Chat-Server e Login-Server, onde a estrutura muda radicalmente, no Game-server muitos comportamentos do jogo se mantiveram integros durante todos esses anos, sem grandes alterações comportamentais, porém toda relação de pacotes CM e SM precisou ser auditada e testada 1 a 1, garantindo que nada ficasse para trás e fora do escopo de pacotes do 5.0 EU, hoje podemos dizer que esse emulador é um verdadeiro AION CLASSIC 5.0 com uma estrutura sólida e otimizada, contudo, a versão final do emulador será totalmente finalizada em Rust, sendo assim, a versão em Java será apenas para facilitar seu desenvolvimento até que esteja totalmente desenvolvido, nesse ponto, ocorrerá a conversão completa classe por classe para Rust novamente.


### Créditos e Avisos Legais
- Créditos preservados aos autores originais da base **Rust POC - Acottis** e **Beyond Aion** e colaboradores da comunidade de emulação Aion (`LICENSE`).
- **Desenvolvimento Aion Classic 5.0:** Lost Academy Group.
- **Aviso de não afiliação:** Este projeto Open Source independente **não possui qualquer afiliação, endosso ou vínculo oficial com a Gameforge 4D GmbH, NCSOFT Corporation ou Beyond Aion**. Todas as marcas pertencem aos seus respectivos proprietários.
