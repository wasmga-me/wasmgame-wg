x = Number(_parent._name) - y;
with(_root)
{
   var j = y;
   while(j > 0)
   {
      drawBlock(flag_array[x + j] = flag_array[x + j - 10],x + j);
      j -= 10;
   }
   if(!x)
   {
      simult--;
   }
   if(!simult)
   {
      drawNextShape();
      drawThisShape();
      startFall();
   }
}
