stop();
Stage.showMenu = false;
this.onEnterFrame = function()
{
   sofar = this.getBytesLoaded();
   total = this.getBytesTotal();
   pc_txt.text = int(sofar / total * 100) + "%";
   if(sofar == total)
   {
      delete this.onEnterFrame;
      nextFrame();
   }
};
