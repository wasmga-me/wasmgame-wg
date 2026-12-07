String.prototype.addCommas = function()
{
   var _loc3_ = this.length;
   var _loc2_ = "";
   var _loc1_ = 0;
   while(_loc1_ <= _loc3_)
   {
      _loc2_ = this.charAt(_loc3_ - _loc1_) + _loc2_;
      if(_loc1_ % 3 == 0 && _loc1_ > 0 && _loc1_ < _loc3_)
      {
         _loc2_ = "," + _loc2_;
      }
      _loc1_ = _loc1_ + 1;
   }
   return _loc2_;
};
game_so = SharedObject.getLocal("neaveTetris");
score = 0;
level = startLevel;
play_btn.onRelease = function()
{
   play();
};
highScores_btn.onRelease = function()
{
   gotoAndStop(25);
};
neave_btn.onRelease = function()
{
   getURL("http://www.neave.com/games/", "_blank");
};
Key.removeListener(this);
