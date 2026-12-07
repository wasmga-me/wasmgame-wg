function setFloor(n)
{
   i = 1;
   while(i <= 16)
   {
      if(i != n)
      {
         this["mc_f" + i]._visible = false;
      }
      else
      {
         this["mc_f" + i]._visible = true;
      }
      i++;
   }
}
this.stop();
