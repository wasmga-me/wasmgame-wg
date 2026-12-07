if(landable.length == 0)
{
   countdown--;
}
t = 0;
while(t < 3)
{
   randomnumber = random(landable.length);
   indexy = landable.splice(randomnumber,1)[0];
   xp = indexy[0];
   yp = indexy[1];
   this["stone" + xp + "," + yp].play();
   t++;
}
