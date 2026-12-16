package quest.cloister_of_kaisinel;

import static com.aionemu.gameserver.model.DialogAction.QUEST_SELECT;
import static com.aionemu.gameserver.model.DialogAction.SETPRO10;

import com.aionemu.gameserver.model.animations.TeleportAnimation;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.questEngine.handlers.CampaignQuestHandler;
import com.aionemu.gameserver.questEngine.model.QuestEnv;
import com.aionemu.gameserver.questEngine.model.QuestState;
import com.aionemu.gameserver.questEngine.model.QuestStatus;
import com.aionemu.gameserver.services.teleport.TeleportService;

/**
 * Campanha 10156 Bound for Inggison (Classic 5.0).
 * Referência oficial: ScriptDLL64.dll (CQSibylle / CQCainus) e dialogs/10000_19999/quest_q10156.html.
 *
 * @author Lost Academy Group
 */
public class _10156BoundForInggison extends CampaignQuestHandler {

	private static final int SIBYLLE = 798408;
	private static final int OUTREMUS = 798926;
	private static final int INGGISON_WORLD_ID = 210050000;
	private static final int BATTLESHIP_KEY = 182215557;
	/** select8_1 (0x0d47): diálogo de reembarque da Sibylle quando o jogador volta sem falar com Outremus. */
	private static final int PAGE_REBOARD = 3399;

	public _10156BoundForInggison() {
		super(10156, 10155);
	}

	@Override
	protected void defineSteps() {
		talk(0, 1, 1, 798600); // Eremitia
		talk(1, 2, 2, 798513); // Calimachos
		talk(2, 3, 3, 203760); // Bellia
		talkGive(3, 4, 4, 182215556, 1, 203782); // Bacchus entrega a pedra de onda de éter (quest_10156a, select4)
		talk(4, 5, 5, SIBYLLE); // Sibylle
		talkGive(5, 6, 6, BATTLESHIP_KEY, 1, 203709); // Clymene entrega a chave do navio (quest_10156b, select6_1)
		talk(6, 7, 7, SIBYLLE); // Sibylle recebe a chave (select7)
		// Mantém START (var=8) em Sanctum para Sibylle não exibir ícone Reward (ScriptDLL64 registra CQSibylle em status=4);
		// ao carregar Inggison (onEnterWorldEvent), promove para REWARD para que apenas Outremus exiba o ícone de recompensa.
		talk(7, 8, 8, SIBYLLE); // Sibylle, select8 SET_SUCCEED: embarca para Inggison (onAdvance)
		reward(OUTREMUS); // Outremus (Cainus), em Inggison
	}

	@Override
	public void register() {
		super.register();
		qe.registerOnEnterWorld(questId);
	}

	@Override
	protected void onAdvance(QuestEnv env, int fromVar, int next) {
		if (fromVar == 6 && next == 7) {
			removeQuestItem(env, BATTLESHIP_KEY, 1);
		} else if (fromVar == 7 && next == 8) {
			toInggison(env);
		}
	}

	@Override
	public boolean onEnterWorldEvent(QuestEnv env) {
		Player player = env.getPlayer();
		QuestState qs = player.getQuestStateList().getQuestState(questId);
		if (qs != null) {
			if (player.getWorldId() == INGGISON_WORLD_ID && qs.getStatus() == QuestStatus.START && qs.getQuestVarById(0) == 8) {
				qs.setStatus(QuestStatus.REWARD);
				updateQuestStatus(env);
				return true;
			}
			if (player.getWorldId() != INGGISON_WORLD_ID && qs.getStatus() == QuestStatus.REWARD) {
				// Ao retornar a Sanctum antes de entregar a Outremus, evita que Sibylle exiba o ícone Reward indevidamente.
				qs.setStatus(QuestStatus.START, false);
				qs.setQuestVar(8);
				updateQuestStatus(env);
				return true;
			}
		}
		return super.onEnterWorldEvent(env);
	}

	@Override
	public boolean onDialogEvent(QuestEnv env) {
		QuestState qs = env.getPlayer().getQuestStateList().getQuestState(questId);
		if (qs != null) {
			boolean awaitingOutremus = (qs.getStatus() == QuestStatus.START && qs.getQuestVarById(0) == 8)
				|| qs.getStatus() == QuestStatus.REWARD;
			// select8_1 (SETPRO10): quem voltou sem falar com o Outremus embarca de novo sem exibir ícone Reward na Sibylle
			if (awaitingOutremus && env.getTargetId() == SIBYLLE) {
				if (env.getDialogActionId() == QUEST_SELECT) {
					return sendQuestDialog(env, PAGE_REBOARD);
				}
				if (env.getDialogActionId() == SETPRO10) {
					toInggison(env);
					return closeDialogWindow(env);
				}
			}
			// Garante entrega em Outremus mesmo se o jogador chegou em Inggison sem acionar onEnterWorldEvent (ex.: teleporte GM)
			if (env.getTargetId() == OUTREMUS && qs.getStatus() == QuestStatus.START && qs.getQuestVarById(0) == 8) {
				qs.setStatus(QuestStatus.REWARD);
				updateQuestStatus(env);
			}
		}
		return super.onDialogEvent(env);
	}

	private static void toInggison(QuestEnv env) {
		// Coordenadas oficiais Classic 5.0 de ScriptDLL64.dll (CQSibylle::0x180b5792a):
		// Inggison Illusion Fortress, diretamente em frente ao Agente Outremus (798926) olhando para ele (H=77).
		TeleportService.teleportTo(env.getPlayer(), INGGISON_WORLD_ID, 1283.0f, 210.0f, 597.0f, (byte) 77, TeleportAnimation.FADE_OUT_BEAM);
	}
}
