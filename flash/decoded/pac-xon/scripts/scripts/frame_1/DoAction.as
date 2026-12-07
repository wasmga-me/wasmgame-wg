stop();
pole.text = "100 %";
this.onEnterFrame = function()
{
   trace(this.getBytesLoaded());
   if(pole.text == "")
   {
      this.stop();
   }
   var _loc2_ = Math.floor(this.getBytesLoaded() / this.getBytesTotal() * 100);
   pole.text = Math.floor(_loc2_) + " %";
   mc_bar.mc._x = mc_bar.mc._width * (-1 + _loc2_ / 100);
   if(this.getBytesLoaded() == this.getBytesTotal())
   {
      pole.text = "100 %";
      this.gotoAndStop("menu");
      delete this.onEnterFrame;
   }
};
