var totalWidth = progBar_mc._width;
if(_framesloaded > 0 && _framesloaded == _totalframes)
{
   gotoAndStop("menu");
   play();
}
else
{
   var percentDone = Math.floor(getBytesLoaded() / getBytesTotal() * 100);
   loaded_txt.text = percentDone + "%";
   if(percentDone < 20)
   {
      loaded_txt.text += "...please be patient";
   }
   else if(percentDone >= 20 && percentDone < 40)
   {
      loaded_txt.text += "...getting closer";
   }
   else if(percentDone >= 40 && percentDone < 50)
   {
      loaded_txt.text += "...you\'re still here?";
   }
   else if(percentDone >= 50 && percentDone < 60)
   {
      loaded_txt.text += "...I love you!";
   }
   else if(percentDone >= 60 && percentDone < 70)
   {
      loaded_txt.text += "...remind me to buy you a drink sometime!";
   }
   else if(percentDone >= 70 && percentDone < 80)
   {
      loaded_txt.text += "...almost there";
   }
   else if(percentDone >= 80 && percentDone < 90)
   {
      loaded_txt.text += "...grease your flippers!";
   }
   if(percentDone > 90)
   {
      loaded_txt.text += "...here we GO!";
   }
   progBar_mc._xscale = - percentDone;
}
