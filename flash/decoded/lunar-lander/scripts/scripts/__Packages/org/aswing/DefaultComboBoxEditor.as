class org.aswing.DefaultComboBoxEditor extends org.aswing.EventDispatcher implements org.aswing.ComboBoxEditor
{
   var addEventListener;
   var createEventObj;
   var dispatchEvent;
   var textField;
   var value;
   static var ON_ACT = org.aswing.EventDispatcher.ON_ACT;
   function DefaultComboBoxEditor()
   {
      super();
      this.value = null;
   }
   function addActionListener(func, obj)
   {
      return this.addEventListener(ON_ACT,func,obj);
   }
   function setEditable(b)
   {
      this.getTextField().setEditable(b);
      this.getTextField().setEnabled(b);
      this.getTextField().setFocusable(b);
   }
   function isEditable()
   {
      return this.getTextField().isEditable();
   }
   function getEditorComponent()
   {
      return this.getTextField();
   }
   function setValue(v)
   {
      this.getTextField().setText(v.toString());
      this.value = v;
   }
   function getValue()
   {
      return this.value;
   }
   function selectAll()
   {
      this.getTextField().selectAll();
      this.getTextField().requestFocus();
   }
   function toString()
   {
      return "DefaultComboBoxEditor[]";
   }
   function getTextField()
   {
      if(this.textField == null)
      {
         this.textField = new org.aswing.JTextField(null,1);
         this.textField.setBorder(null);
         this.textField.setForeground(org.aswing.UIManager.getColor("ComboBox.foreground"));
         this.textField.setTriggerEnabled(false);
         this.textField.setOpaque(false);
         this.initHandler();
      }
      return this.textField;
   }
   function initHandler()
   {
      this.textField.addActionListener(this.__textFieldActed,this);
      this.textField.addEventListener(org.aswing.Component.ON_FOCUS_LOST,this.__grapValueFormText,this);
   }
   function __grapValueFormText()
   {
      this.value = this.getTextField().getText();
   }
   function __textFieldActed()
   {
      this.__grapValueFormText();
      this.dispatchEvent(this.createEventObj(ON_ACT));
   }
}
