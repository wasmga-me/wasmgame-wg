class org.aswing.plaf.basic.BasicCheckBoxUI extends org.aswing.plaf.basic.BasicRadioButtonUI
{
   static var checkBoxUI;
   static var propertyPrefix = "CheckBox.";
   function BasicCheckBoxUI()
   {
      super();
   }
   static function createInstance(c)
   {
      if(checkBoxUI == null)
      {
         checkBoxUI = new org.aswing.plaf.basic.BasicCheckBoxUI();
      }
      return checkBoxUI;
   }
   function getPropertyPrefix()
   {
      return propertyPrefix;
   }
}
