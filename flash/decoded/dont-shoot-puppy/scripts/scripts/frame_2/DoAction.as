stop();
_root.Blackout._alpha = 0;
minutes = Math.floor(_global.timespent / 60);
seconds = Math.floor(_global.timespent - minutes * 60);
_global.level -= 1;
if(_global.level > _global.highscore)
{
   _global.highscore = _global.level;
}
if(_global.level == 15)
{
   _root.TitleText.text = "Congratulations! You Won.";
   Sign.gotoAndStop("happy");
}
else
{
   _root.TitleText.text = "You lost.";
   Sign.gotoAndStop("sad");
}
_root.LastLevelText.text = "Last Level Completed: " + _global.level;
_root.HighestLevelText.text = "Your Highest Level Completed: " + _global.highscore;
_root.TimeSpentText.text = "Time Spent Not Shooting the Puppy: " + minutes + " min " + seconds + " sec";
