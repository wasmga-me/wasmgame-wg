String.prototype.addCommas = function()
{
   var len = this.length;
   var str = "";
   var i = 0;
   while(i <= len)
   {
      str = this.charAt(len - i) + str;
      if(i % 3 == 0 && i > 0 && i < len)
      {
         str = "," + str;
      }
      i++;
   }
   return str;
};
score = 0;
