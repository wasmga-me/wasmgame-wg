stop();
Stage.showMenu = false;
_root.onEnterFrame = function()
{
   preload_text = Math.round(getBytesLoaded() / getBytesTotal() * 100) + "%";
   if(getBytesLoaded() == getBytesTotal())
   {
      onEnterFrame = false;
      play();
   }
};
