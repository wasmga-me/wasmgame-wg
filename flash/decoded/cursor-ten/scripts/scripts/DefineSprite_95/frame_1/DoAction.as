this.stop();
this.onEnterFrame = function()
{
   if(this.sw1_1.getStat())
   {
      this.staire.setDisp(true);
   }
   else
   {
      this.staire.setDisp(false);
   }
};
