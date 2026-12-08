stop();
showScores = function()
{
   var _loc2_ = 10;
   var _loc3_;
   var _loc1_;
   while(_loc2_ > 0)
   {
      _loc3_ = scoreboard_lv["name" + (page + _loc2_)];
      var s = scoreboard_lv["score" + (page + _loc2_)];
      _loc1_ = this["line" + _loc2_ + "_mc"];
      _loc1_.rank_txt.text = page + _loc2_ + ".";
      _loc1_.name_txt.text = !_loc3_.length ? "-" : _loc3_.toLowerCase();
      _loc1_.score_txt.text = !s.length ? "-" : s.addCommas();
      _loc1_.rank_txt.textColor = _loc1_.name_txt.textColor = _loc1_.score_txt.textColor = !(game_so.data.playerName.length && _loc3_.toLowerCase() == game_so.data.playerName.toLowerCase()) ? 7833770 : 16777215;
      _loc1_._visible = true;
      loading_mc._visible = false;
      _loc2_ = _loc2_ - 1;
   }
};
page = 0;
maxScore = 100;
scoreboard_lv = new LoadVars();
if(score > 0 && game_so.data.playerName.length > 0)
{
   scoreboard_lv.score = score;
   scoreboard_lv.name = game_so.data.playerName.toLowerCase();
}
scoreboard_lv.game = "tetris";
scoreboard_lv.sendAndLoad("http://www.bofunk.com/media/games/Tetris/games_score_sql.php",scoreboard_lv,"POST");
scoreboard_lv.onLoad = function(success)
{
   if(success)
   {
      if(Boolean(scoreboard_lv.success))
      {
         next_btn._visible = true;
         if(scoreboard_lv.maxScore.length > 0)
         {
            maxScore = Number(scoreboard_lv.maxScore);
         }
         showScores();
      }
      else
      {
         loading_mc.errorMsg = scoreboard_lv.errorMsg.toLowerCase();
         loading_mc.gotoAndStop(2);
      }
   }
   else
   {
      loading_mc.errorMsg = "could not access scores.";
      loading_mc.gotoAndStop(2);
   }
};
score = 0;
next_btn._visible = last_btn._visible = false;
last_btn.onPress = function()
{
   page -= 10;
   if(page < 0)
   {
      page = 0;
   }
   if(page < 10)
   {
      last_btn._visible = false;
   }
   next_btn._visible = true;
   showScores();
};
next_btn.onPress = function()
{
   page += 10;
   if(page > maxScore)
   {
      page = maxScore;
   }
   if(page > maxScore - 20)
   {
      next_btn._visible = false;
   }
   last_btn._visible = true;
   showScores();
};
newGame_btn.onRelease = function()
{
   gotoAndStop(2);
};
