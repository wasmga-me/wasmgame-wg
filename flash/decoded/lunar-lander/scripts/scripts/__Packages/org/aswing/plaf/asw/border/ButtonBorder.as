class org.aswing.plaf.asw.border.ButtonBorder extends org.aswing.plaf.basic.border.ButtonBorder
{
   static var aswInstance;
   function ButtonBorder()
   {
      super();
   }
   static function createInstance()
   {
      if(aswInstance == null)
      {
         aswInstance = new org.aswing.plaf.asw.border.ButtonBorder();
      }
      else
      {
         aswInstance.reloadColors();
      }
      return aswInstance;
   }
}
