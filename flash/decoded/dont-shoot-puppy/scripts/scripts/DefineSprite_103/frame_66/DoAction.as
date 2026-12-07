function pupstop()
{
   clearInterval(_global.pupstoptime);
   gotoAndStop("done2");
   play();
}
stop();
_global.pupstoptime = setInterval(pupstop,1000);
