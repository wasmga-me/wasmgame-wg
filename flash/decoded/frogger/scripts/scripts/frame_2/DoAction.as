function addCommas(s)
{
   var _loc3_ = s.length;
   var _loc2_ = "";
   var _loc1_ = 0;
   while(_loc1_ <= _loc3_)
   {
      _loc2_ = s.charAt(_loc3_ - _loc1_) + _loc2_;
      if(_loc1_ % 3 == 0 && _loc1_ > 0 && _loc1_ < _loc3_)
      {
         _loc2_ = "," + _loc2_;
      }
      _loc1_ = _loc1_ + 1;
   }
   return _loc2_;
}
stop();
var game_so = SharedObject.getLocal("neaveFrogger");
var gameOver = false;
var score = 0;
var level = 1;
var lives = 3;
play_btn.onRelease = function()
{
   gotoAndStop("start");
   play();
};
scores_btn.onRelease = function()
{
   gotoAndStop(12);
};
quit_btn.onRelease = function()
{
   getURL("javascript:quitGame();void(0);");
};
neave_btn.onRelease = function()
{
   getURL("http://www.neave.com/games/", "_top");
};
