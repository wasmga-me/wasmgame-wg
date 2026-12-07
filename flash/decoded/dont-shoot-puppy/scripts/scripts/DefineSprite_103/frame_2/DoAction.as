function pupstop()
{
   clearInterval(_global.pupstoptime);
   if(_global.dream == 0)
   {
      play();
   }
   else
   {
      gotoAndStop("dreamdone");
      play();
   }
}
stop();
_global.pupstoptime = setInterval(pupstop,1000);
