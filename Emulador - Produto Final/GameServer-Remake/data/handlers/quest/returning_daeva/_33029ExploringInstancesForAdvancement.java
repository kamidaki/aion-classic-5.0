package quest.returning_daeva;

import static com.aionemu.gameserver.model.DialogAction.*;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.questEngine.handlers.AbstractQuestHandler;
import com.aionemu.gameserver.questEngine.model.QuestEnv;
import com.aionemu.gameserver.questEngine.model.QuestState;
import com.aionemu.gameserver.questEngine.model.QuestStatus;

/**
 * Returning Daeva Guide Quest 33029: Exploring Instances for Advancement.
 *
 * @author Lost Academy Group
 */
public class _33029ExploringInstancesForAdvancement extends AbstractQuestHandler {

	private static final int RETURNINERK = 801843;

	public _33029ExploringInstancesForAdvancement() {
		super(33029);
	}

	@Override
	public void register() {
		qe.registerQuestNpc(RETURNINERK).addOnQuestStart(questId);
		qe.registerQuestNpc(RETURNINERK).addOnTalkEvent(questId);
		qe.registerOnEnterWorld(questId);
	}

	@Override
	public boolean onEnterWorldEvent(QuestEnv env) {
		Player player = env.getPlayer();
		QuestState qs = player.getQuestStateList().getQuestState(questId);
		if (qs != null && qs.getStatus() == QuestStatus.START && player.isInInstance()) {
			qs.setStatus(QuestStatus.REWARD);
			updateQuestStatus(env);
			return true;
		}
		return false;
	}

	@Override
	public boolean onDialogEvent(QuestEnv env) {
		Player player = env.getPlayer();
		QuestState qs = player.getQuestStateList().getQuestState(questId);
		int dialogActionId = env.getDialogActionId();
		if (env.getTargetId() != RETURNINERK) {
			return false;
		}
		if (qs == null || qs.isStartable()) {
			if (dialogActionId == QUEST_SELECT) {
				return sendQuestDialog(env, 1011);
			}
			return sendQuestStartDialog(env);
		} else if (qs.getStatus() == QuestStatus.REWARD) {
			if (dialogActionId == USE_OBJECT) {
				return sendQuestDialog(env, 10002);
			}
			return sendQuestEndDialog(env);
		}
		return false;
	}
}
