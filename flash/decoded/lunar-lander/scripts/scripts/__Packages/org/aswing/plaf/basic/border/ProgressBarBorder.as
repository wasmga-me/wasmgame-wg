class org.aswing.plaf.basic.border.ProgressBarBorder extends org.aswing.border.LineBorder implements org.aswing.plaf.UIResource
{
   static var instance;
   function ProgressBarBorder()
   {
      super(new org.aswing.border.EmptyBorder(null,new org.aswing.Insets(1,1,1,1)),org.aswing.UIManager.getColor("ProgressBar.foreground"));
   }
   static function createInstance()
   {
      if(instance == null)
      {
         instance = new org.aswing.plaf.basic.border.ProgressBarBorder();
      }
      return instance;
   }
}
