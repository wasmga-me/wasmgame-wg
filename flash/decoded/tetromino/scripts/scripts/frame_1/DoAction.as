stop();
Stage.showMenu = false;
startLevel = 1;
this.onEnterFrame = function()
{
   var _loc1_ = this;
   sofar = _loc1_.getBytesLoaded();
   total = _loc1_.getBytesTotal();
   if(sofar == total)
   {
      delete _loc1_.onEnterFrame;
      nextFrame();
   }
};
