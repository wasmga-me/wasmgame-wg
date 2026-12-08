call("action");
if(p1score == "9")
{
   gotoAndPlay(7);
}
else if(p2score == "9")
{
   gotoAndPlay(68);
}
if(getProperty("/ball", _X) < "240" or speedx < "0")
{
   if(getProperty("/paddle2", _Y) < "148")
   {
      setProperty("/paddle2", _Y, getProperty("/paddle2", _Y) + "1");
   }
   else if("148" < getProperty("/paddle2", _Y))
   {
      setProperty("/paddle2", _Y, getProperty("/paddle2", _Y) - "1");
   }
   else
   {
      setProperty("/paddle2", _Y, "148");
   }
}
else if("1" < random("100"))
{
   if(getProperty("/ball", _Y) < getProperty("/paddle2", _Y))
   {
      setProperty("/paddle2", _Y, getProperty("/paddle2", _Y) - random("8") - "1");
   }
   else
   {
      setProperty("/paddle2", _Y, getProperty("/paddle2", _Y) + random("8") + "1");
   }
}
movespeed = getProperty("/paddle3", _Y) - "148";
setProperty("/paddle1", _Y, getProperty("/paddle1", _Y) + movespeed / "20");
if("253" < getProperty("/paddle2", _Y))
{
   setProperty("/paddle2", _Y, "253");
}
else if(getProperty("/paddle2", _Y) < "44")
{
   setProperty("/paddle2", _Y, "44");
}
if("253" < getProperty("/paddle1", _Y))
{
   setProperty("/paddle1", _Y, "253");
}
else if(getProperty("/paddle1", _Y) < "44")
{
   setProperty("/paddle1", _Y, "44");
}
