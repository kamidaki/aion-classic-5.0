package quest.nightmare_circus;

import static com.aionemu.gameserver.model.DialogAction.*;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.questEngine.handlers.AbstractQuestHandler;
import com.aionemu.gameserver.questEngine.model.QuestEnv;
import com.aionemu.gameserver.questEngine.model.QuestState;
import com.aionemu.gameserver.questEngine.model.QuestStatus;

/**
 * @author Lost Academy Group
 */
public class _80341EventAHallowedEve extends AbstractQuestHandler {

	public _80341EventAHallowedEve() {
		super(80341);
	}

	@Override
	public void register() {
		qe.registerQuestNpc(801843).addOnQuestStart(questId);
		qe.registerQuestNpc(801843).addOnQuestStart(questId);
		qe.registerQuestNpc(801843).addOnQuestStart(questId);
		qe.registerQuestNpc(801843).addOnQuestStart(questId);
		qe.registerQuestNpc(801843).addOnQuestStart(questId);
		qe.registerQuestNpc(801843).addOnQuestStart(questId);
		qe.registerQuestNpc(801843).addOnQuestStart(questId);
		qe.registerQuestNpc(801843).addOnQuestStart(questId);
		qe.registerQuestNpc(801843).addOnQuestStart(questId);
		qe.registerQuestNpc(801843).addOnTalkEvent(questId);
		qe.registerQuestNpc(801843).addOnTalkEvent(questId);
		qe.registerQuestNpc(801843).addOnTalkEvent(questId);
		qe.registerQuestNpc(801843).addOnTalkEvent(questId);
		qe.registerQuestNpc(801843).addOnTalkEvent(questId);
		qe.registerQuestNpc(801843).addOnTalkEvent(questId);
		qe.registerQuestNpc(801843).addOnTalkEvent(questId);
		qe.registerQuestNpc(801843).addOnTalkEvent(questId);
		qe.registerQuestNpc(801843).addOnTalkEvent(questId);
	}

	@Override
	public boolean onDialogEvent(QuestEnv env) {
		Player player = env.getPlayer();
		QuestState qs = player.getQuestStateList().getQuestState(questId);
		int dialogActionId = env.getDialogActionId();
		int targetId = env.getTargetId();
		boolean isTargetValidQuestNpc = targetId == 801843 || targetId == 801843 || targetId == 801843 || targetId == 801843 || targetId == 801843
			|| targetId == 801843 || targetId == 801843 || targetId == 801843 || targetId == 801843;

		if (qs == null || qs.isStartable()) {
			if (isTargetValidQuestNpc) {
				if (dialogActionId == QUEST_SELECT)
					return sendQuestDialog(env, 1011);
				else
					return sendQuestStartDialog(env);
			}
		}

		if (qs == null)
			return false;
		else if (qs.getStatus() == QuestStatus.START) {
			int var = qs.getQuestVarById(0);
			if (isTargetValidQuestNpc) {
				switch (dialogActionId) {
					case QUEST_SELECT:
						return var == 0 && sendQuestDialog(env, 2375);
					case SELECT_QUEST_REWARD:
						changeQuestStep(env, 0, 0, true);
						return sendQuestDialog(env, 5);
				}
			}
		} else if (qs.getStatus() == QuestStatus.REWARD) {
			if (isTargetValidQuestNpc) {
				return sendQuestEndDialog(env);
			}
		}
		return false;
	}
}
