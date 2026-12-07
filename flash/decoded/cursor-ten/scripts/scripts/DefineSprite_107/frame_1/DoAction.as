this.stop();
this.onEnterFrame = function()
{
   if(_parent.mc_f6.sw.getStat() && this.sw1_2.getStat() && this.sw1_3.getStat() && this.sw1_4.getStat())
   {
      this.staire.setDisp(true);
   }
   else
   {
      this.staire.setDisp(false);
   }
};
