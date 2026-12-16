package quest.steel_rake;

import static com.aionemu.gameserver.model.DialogAction.*;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.questEngine.handlers.AbstractQuestHandler;
import com.aionemu.gameserver.questEngine.model.QuestEnv;
import com.aionemu.gameserver.questEngine.model.QuestState;
import com.aionemu.gameserver.questEngine.model.QuestStatus;

/**
 * Steel Rake Quest 4208: Truth of the Bookmark.
 *
 * @author Lost Academy Group
 */
public class _4208TruthOfTheBookmark extends AbstractQuestHandler {

	private static final int END_NPC = 204170; // Fjuedil

	public _4208TruthOfTheBookmark() {
		super(4208);
	}

	@Override
	public void register() {
		qe.registerQuestNpc(END_NPC).addOnTalkEvent(questId);
	}

	@Override
	public boolean onDialogEvent(QuestEnv env) {
		Player player = env.getPlayer();
		QuestState qs = player.getQuestStateList().getQuestState(questId);
		int dialogActionId = env.getDialogActionId();
		if (env.getTargetId() != END_NPC || qs == null) {
			return false;
		}
		if (qs.getStatus() == QuestStatus.START) {
			if (dialogActionId == QUEST_SELECT) {
				return sendQuestDialog(env, 2375);
			} else if (dialogActionId == SELECT_QUEST_REWARD) {
				removeQuestItem(env, 182209103, 1);
				return defaultCloseDialog(env, 0, 0, true, true);
			}
		} else if (qs.getStatus() == QuestStatus.REWARD) {
			return sendQuestEndDialog(env);
		}
		return false;
	}
}
