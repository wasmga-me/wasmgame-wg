stop();
gamemode = 1;
var i = 0;
while(i < maxSticks)
{
   sticksA[i].mode = -1;
   i++;
}
kills = 0;
ticks = 0;
convertticks = -1;
dispscore = score + totalscore;
dispkills = kills + totalkills;
advanceLevel(1);
