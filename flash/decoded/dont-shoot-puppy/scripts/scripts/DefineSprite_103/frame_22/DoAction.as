function pupstop()
{
   clearInterval(pupstoptime);
   play();
}
stop();
pupstoptime = setInterval(pupstop,1000);
