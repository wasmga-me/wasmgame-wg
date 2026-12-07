stop();
Stage.showMenu = false;
timer_mc._visible = false;
timer_mc.onEnterFrame = function()
{
   var _loc1_ = this;
   var sofar = getBytesLoaded();
   var _loc2_ = getBytesTotal();
   var _loc3_ = sofar / _loc2_ * 160;
   if(_loc3_ > 14)
   {
      _loc1_._visible = true;
      _loc1_.top_mc._x = 5 - _loc3_;
      _loc1_.bar_mc._width = - _loc1_.top_mc._x - 9;
      if(sofar == _loc2_)
      {
         delete _loc1_.onEnterFrame;
         gotoAndStop("loaded");
      }
   }
};
