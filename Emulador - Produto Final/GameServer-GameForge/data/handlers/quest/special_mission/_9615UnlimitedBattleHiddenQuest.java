package quest.special_mission;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.questEngine.handlers.AbstractQuestHandler;
import com.aionemu.gameserver.questEngine.model.QuestEnv;
import com.aionemu.gameserver.questEngine.model.QuestState;
import com.aionemu.gameserver.questEngine.model.QuestStatus;
import com.aionemu.gameserver.services.QuestService;

/**
 * Hidden Quest 9615: Unlimited Battle Hidden Quest.
 *
 * @author Lost Academy Group
 */
public class _9615UnlimitedBattleHiddenQuest extends AbstractQuestHandler {

	public _9615UnlimitedBattleHiddenQuest() {
		super(9615);
	}

	@Override
	public void register() {
		qe.registerOnKillInWorld(300350000, questId);
		qe.registerOnKillInWorld(300360000, questId);
		qe.registerOnKillInWorld(300450000, questId);
	}

	@Override
	public boolean onKillInWorldEvent(QuestEnv env) {
		Player player = env.getPlayer();
		QuestState qs = player.getQuestStateList().getQuestState(questId);
		if (qs != null && qs.getStatus() == QuestStatus.START) {
			qs.setStatus(QuestStatus.REWARD);
			QuestService.finishQuest(env);
			return true;
		}
		return false;
	}
}
