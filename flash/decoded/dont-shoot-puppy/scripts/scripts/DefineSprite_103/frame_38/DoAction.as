function pupstop()
{
   clearInterval(_global.pupstoptime);
   play();
}
stop();
_global.pupstoptime = setInterval(pupstop,1500);
