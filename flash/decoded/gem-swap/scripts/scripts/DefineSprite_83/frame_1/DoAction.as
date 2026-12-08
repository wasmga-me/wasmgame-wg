function sync()
{
   var _loc2_ = _parent;
   var _loc1_ = "</font>" + score.toString();
   while(_loc1_.length < 15)
   {
      _loc1_ = "0" + _loc1_;
   }
   panel = "<font color=\'#18528C\'>" + _loc1_;
   if(_loc2_.score == score)
   {
      return false;
   }
   if(Math.abs(_loc2_.score - score) < 5)
   {
      score = _loc2_.score;
      return true;
   }
   var _loc3_ = Math.floor((_loc2_.score - score) / 20);
   if(Math.abs(_loc3_) < 5)
   {
      if(_loc3_ < 0)
      {
         _loc3_ = -5;
      }
      else
      {
         _loc3_ = 5;
      }
   }
   score += _loc3_;
   if(score < _loc2_.score && scoreDiff < 0 || score > _loc2_.score && scoreDiff > 0)
   {
      score = _loc2_.score;
   }
   return true;
}
stop();
if(!active)
{
   active = false;
   score = 0;
   panel = "<font color=\'#18528C\'>0000000</font>0";
}
