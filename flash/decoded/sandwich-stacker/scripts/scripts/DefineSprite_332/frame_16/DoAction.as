this.onEnterFrame = function()
{
   if(_parent.v.moving)
   {
      gotoAndStop("retourPause");
      play();
      this.onEnterFrame = null;
   }
};
