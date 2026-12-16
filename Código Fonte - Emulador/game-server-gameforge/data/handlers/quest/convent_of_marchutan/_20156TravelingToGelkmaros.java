package quest.convent_of_marchutan;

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
 * Campanha 20156 Traveling to Gelkmaros (Classic 5.0).
 * Referência oficial: ScriptDLL64.dll (CQTigrina / CQHler) e dialogs/20000_29999/quest_q20156.html.
 *
 * @author Lost Academy Group
 */
public class _20156TravelingToGelkmaros extends CampaignQuestHandler {

	private static final int TIGRINA = 798409;
	private static final int RICHELLE = 799225;
	private static final int GELKMAROS_WORLD_ID = 220070000;
	/** select6_2 (0x0af2 = 2802): diálogo de reembarque da Tigrina (anteriormente 2718 inexistente -> Load Fail). */
	private static final int PAGE_REBOARD = 2802;

	public _20156TravelingToGelkmaros() {
		super(20156, 20155);
	}

	@Override
	protected void defineSteps() {
		talk(0, 1, 1, 798800); // Agehia
		talk(1, 2, 2, TIGRINA); // Tigrina
		talk(2, 3, 3, 204202); // Nekai
		talk(3, 4, 4, 204073); // Grer
		talk(4, 5, 5, 204283); // Shugo_DC1_19
		// Mantém START (var=6) em Pandaemonium para Tigrina não exibir ícone Reward (ScriptDLL64 registra CQTigrina em status=4);
		// ao carregar Gelkmaros (onEnterWorldEvent), promove para REWARD para que apenas Richelle/Hler exiba o ícone de recompensa.
		talk(5, 6, 6, TIGRINA); // Tigrina, select6_1 SETPRO6: embarca para Gelkmaros (onAdvance)
		reward(RICHELLE); // Richelle (Hler), em Gelkmaros
	}

	@Override
	public void register() {
		super.register();
		qe.registerOnEnterWorld(questId);
	}

	@Override
	protected void onAdvance(QuestEnv env, int fromVar, int next) {
		if (next == 6) {
			toGelkmaros(env);
		}
	}

	@Override
	public boolean onEnterWorldEvent(QuestEnv env) {
		Player player = env.getPlayer();
		QuestState qs = player.getQuestStateList().getQuestState(questId);
		if (qs != null) {
			if (player.getWorldId() == GELKMAROS_WORLD_ID && qs.getStatus() == QuestStatus.START && qs.getQuestVarById(0) == 6) {
				qs.setStatus(QuestStatus.REWARD);
				updateQuestStatus(env);
				return true;
			}
			if (player.getWorldId() != GELKMAROS_WORLD_ID && qs.getStatus() == QuestStatus.REWARD) {
				qs.setStatus(QuestStatus.START, false);
				qs.setQuestVar(6);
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
			boolean awaitingRichelle = (qs.getStatus() == QuestStatus.START && qs.getQuestVarById(0) == 6)
				|| qs.getStatus() == QuestStatus.REWARD;
			// select6_2 (SETPRO10): quem voltou sem falar com Richelle/Hler embarca de novo
			if (awaitingRichelle && env.getTargetId() == TIGRINA) {
				if (env.getDialogActionId() == QUEST_SELECT) {
					return sendQuestDialog(env, PAGE_REBOARD);
				}
				if (env.getDialogActionId() == SETPRO10) {
					toGelkmaros(env);
					return closeDialogWindow(env);
				}
			}
			if (env.getTargetId() == RICHELLE && qs.getStatus() == QuestStatus.START && qs.getQuestVarById(0) == 6) {
				qs.setStatus(QuestStatus.REWARD);
				updateQuestStatus(env);
			}
		}
		return super.onDialogEvent(env);
	}

	private static void toGelkmaros(QuestEnv env) {
		// Coordenadas oficiais Classic 5.0 de ScriptDLL64.dll (CQTigrina::0x180b521e1):
		// Gelkmaros Fortress, diretamente em frente à Agente Richelle/Hler (799225) olhando para ela (H=39).
		TeleportService.teleportTo(env.getPlayer(), GELKMAROS_WORLD_ID, 1769.0f, 2958.0f, 556.0f, (byte) 39, TeleportAnimation.FADE_OUT_BEAM);
	}
}
